"""Run stock and overlay checks in the disposable Cargo tree."""
import os
from pathlib import Path
import platform
import shutil

import check
import combined
import linked
from adapter import bypass, overlay

work = check.work
tool = "exact-apple-tool"
ratchet = "ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result"
# This out-of-scope test calls terminate(1). The lane can signal only its own children.
skip = "terminating_an_exited_process_is_done_and_a_refused_signal_is_not"


def test(log, flags=(), target=("--lib",), package=tool):
    result = overlay.test(package, flags, log, target)
    output = (work / log).read_text()
    result["output"] = [s for s in output.splitlines() if "Swift has " in s]
    if result["exit"] and not result["output"]:
        result["output"] = output[-2400:].replace(str(work), "$AT_WORK")
    return result


def failures(result):
    return sorted(result.get("failures", []))


def integrate():
    stock = test("stock.log", ["--exact", ratchet])
    overlay.install()
    direct = bypass.check()
    hooks = test("hooks.log", ["build::swift_hooks::"])
    checks = [hooks]
    # The second pan test selects a conflict without calling the hook
    # emitters. Use the real selection adapter to exercise that input too.
    joined = combined.build(["controls", "selection"])
    directory = work / "joined"
    shutil.copyfile(directory / "abi/apple_join.rs", directory / "abi/apple_tool.rs")
    shutil.copyfile(work / "gesture.h", directory / "gesture.h")
    linked.install_selection(overlay.tool)
    # build.rs links the archive named by AT_WORK. Force relinking even on
    # consecutive runs where both static libraries have the same basename.
    script = overlay.tool / "build.rs"
    script.write_text(script.read_text().replace("fn main() {",
        'fn main() {\n    println!("cargo:rerun-if-env-changed=AT_WORK");'))
    os.environ["AT_WORK"] = str(directory)
    try:
        for name in ["pan_tests.rs", "control_hooks.rs", "gesture_hooks.rs"]:
            original = (Path(os.environ["RUST_TREE"]) / "apple/tool/src/build" / name).read_bytes()
            actual = (overlay.tool / "src/build" / name).read_bytes()
            if name == "pan_tests.rs":
                assert actual == original
            elif name == "control_hooks.rs":
                assert actual.endswith(original[original.index(b"#[test]"):])
        pan = test("pan.log", ["build::swift_hooks::tests::pan::"])
        if pan["passed"] != 2:
            raise ValueError(pan)
        checks.append(pan)
        if platform.system() == "Darwin":
            checks.append(test("date.log", target=("--test", "date_picker")))
        library = test("library.log", ["--skip", skip])
        dep = ("--no-fail-fast",) if platform.system() == "Darwin" else ("--lib",)
        checks.append(test("mac.log", target=dep, package="exact-macos"))
    finally:
        os.environ["AT_WORK"] = str(work)
    matched = (failures(library) == failures(stock) and stock["output"] == library["output"]
               and library["failed"] == stock["failed"] and stock["passed"] + stock["failed"] == 1
               and bool(library["passed"]) and bool(library["exit"]) == bool(stock["exit"])
               and (not stock["exit"] or (stock["failed"] == 1 and bool(stock["output"]))))
    joined.pop("order")
    return dict(claimed=False, stock=stock, library=library, matched_stock=matched,
                adapter=direct, joined=joined, suites=checks, excluded=skip,
                passed_comparison=matched and all(x["passed"] and not x["exit"] for x in checks))
