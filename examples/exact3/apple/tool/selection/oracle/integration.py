"""Compare the stock package with selection alone replaced by the K library."""
import csv
from hashlib import sha256
import importlib.util
import json
import os
from pathlib import Path
import platform
import re
import shutil
import sys
import subprocess

group = Path(__file__).resolve().parents[1]
root = group.parent
sys.path.insert(0, str(root / "oracle"))
from adapter import overlay
import compiler_guard
import linked

work = overlay.work
folder = work / "selection"
reference = Path(os.environ["RUST_TREE"]).resolve()
excluded = "terminating_an_exited_process_is_done_and_a_refused_signal_is_not"


def digest(file):
    return sha256(file.read_bytes()).hexdigest()


def inventory():
    tests = {}
    with (group/"coverage.csv").open() as file:
        for row in csv.DictReader(file):
            path = row["rust_path"]
            data = (reference/path).read_bytes()
            if len(data.splitlines()) != int(row["rust_lines"]):
                raise ValueError(path + " line count changed")
            if row["kind"] == "test":
                if data != (overlay.tree/path).read_bytes():
                    raise ValueError(path + " was modified")
                tests[path] = dict(sha256=sha256(data).hexdigest(), cases=data.count(b"#[test]"))
    return tests


def install():
    # Reuse the lead's exact selection rewrite, without bringing the
    # controls or store adapters into either side of this comparison.
    tool = overlay.tool
    (work/"joined").mkdir(exist_ok=True)
    for name in ("apple_join", "apple_tool"):
        shutil.copyfile(folder/"abi/selection.rs", folder/f"abi/{name}.rs")
    shutil.copyfile(folder/"libselection.a", folder/"libat.a")
    if (tool/"build.rs").exists():
        raise RuntimeError("expected a clean Rust workspace before linking")
    shutil.copyfile(root/"oracle/adapter/build.rs", tool/"build.rs")
    (tool/"src/at_bridge.rs").write_text('include!(concat!(env!("AT_WORK"), "/abi/apple_tool.rs"));\n')
    with (tool/"src/lib.rs").open("a") as file:
        file.write("\nmod at_bridge;\n")
    linked.install_selection(tool)
    return json.loads((work/"joined/selection-bodies.json").read_text())


def failures(raw):
    # Include the failing assertion even if a full Swift stack follows.
    blocks = re.findall(r"^---- [^\n]* stdout ----.*?(?=^---- |^failures:|\Z)", raw, re.M|re.S)
    return [block[:1600].replace(str(work.parent.parent), "$SCRATCH").strip() for block in blocks]


def suite(mode, name, package, flags, target=("--lib",)):
    log = f"selection/{mode}-{name}.log"
    stats = overlay.test(package, flags, log, target=target)
    raw = (work/log).read_text()
    if not stats["suites"]:
        raise RuntimeError(raw[-2200:])
    if stats["exit"] and not stats["failed"]:
        raise RuntimeError(raw[-2200:])
    return summarize(name, stats, raw)


def summarize(name, stats, raw):
    # The world tests run nested Cargo suites before their own line
    # finishes. The dependent also emits a codesign diagnostic.
    # Only a standalone outer result ends those cases.
    if name in ("library", "dependent"):
        raw = re.sub(r"^(test \S+ \.\.\. )(?!(?:ok|FAILED|ignored)\b).*?^(ok|FAILED)$",
                     r"\1\2", raw, flags=re.M|re.S)
    cases = re.findall(r"^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)", raw, re.M)
    for status, field in (("ok","passed"), ("FAILED","failed"), ("ignored","ignored")):
        if sum(s == status for _, s in cases) != stats[field]:
            raise RuntimeError(f"incomplete case list for {name} {field}")
    stats["test_names_sha256"] = sha256(json.dumps(sorted(n for n, _ in cases)).encode()).hexdigest()
    stats["outcomes_sha256"] = sha256(json.dumps(sorted(cases)).encode()).hexdigest()
    if stats["exit"]:
        stats["output"] = failures(raw)
    if name == "selection":
        stats["cases"] = [case for case, status in cases if status == "ok"]
        if not stats["cases"] or stats["failed"]:
            raise RuntimeError(stats)
    if name == "dependent" and (not stats["passed"] or stats["exit"]):
        print("Dependent failed", stats, flush=True)
    return stats


def suites(mode):
    tool = "exact-apple-tool"
    results = {}
    def check(name, *args):
        results[name] = suite(mode, name, *args)
        (folder/f"{mode}.json").write_text(json.dumps(results, indent=2)+"\n")
    check("selection", tool, ["selection::"])
    check("suspension", tool, ["--ignored", "selection::tests::suspension::"])
    check("clock", tool, [], ("--test", "clock_selection"))
    if platform.system() == "Darwin":
        check("dependent", "exact-macos", [], ("--no-fail-fast",))
    else:
        check("dependent", "exact-macos", [])
    # The omitted case sends SIGTERM to PID 1. The lane cannot signal it.
    check("library", tool, ["--skip", excluded])
    return results


def linked_probe():
    spec = importlib.util.spec_from_file_location("selection_probe", group/"oracle/adapter/probe.py")
    probe = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(probe)
    traces = probe.verify()
    observed = set(traces["observed_calls"])
    exports = set(re.findall(r"^pub fn at_(selection_\w+)\(", (folder/"abi/selection.rs").read_text(), re.M))
    vendor = set(re.findall(r"at_bridge::(cp_\w+)", (group/"oracle/adapter/queries.rs").read_text()))
    if vendor != {"cp_display_dictionary"}:
        raise ValueError("check direct provider calls")
    exports.update(vendor)
    # These are called inside K. No production Rust adapter forwards to them.
    internal = {"selection_app_sources", "selection_style_reads",
                "selection_image_roots", "selection_vector_sites"}
    if exports - observed != internal or observed - exports:
        raise RuntimeError(f"unprobed ABI: {sorted(exports - observed)} extra {sorted(observed - exports)}")
    traces["internal"] = sorted(internal)
    return traces


def differences(original, replacement):
    compare = ("suites", "passed", "failed", "ignored", "filtered", "exit", "failures",
               "test_names_sha256", "outcomes_sha256")
    if set(original) != set(replacement):
        raise RuntimeError("mismatched suites")
    diff = {name:[k for k in compare if original[name].get(k) != row.get(k)]
            for name, row in replacement.items()}
    return {k:v for k,v in diff.items() if v}


def run():
    identity = compiler_guard.identity()
    before = Path.cwd()
    old = os.environ.copy()
    try:
        os.chdir(root)
        os.environ.update(EXACT_APPLE_CATALOGUE_CACHE=str(work/"catalogue-cache"),
                          EXACT_HOURLY_PRODUCTS=str(work/"test-products"))
        tests = inventory()
        original = suites("stock")
        os.environ["AT_WORK"] = str(folder)
        audit = install()
        if inventory() != tests:
            raise RuntimeError("selection test inputs changed")
        replacement = suites("linked")
        traces = linked_probe()
        result = dict(claimed=False, tests=tests, audit=audit, adapter=traces,
                      stock=original, linked=replacement, excluded=excluded,
                      archive_sha256=digest(folder/"libselection.a"), **identity)
        result["differences"] = differences(original, replacement)
        compiler_guard.verify(identity)
        (folder/"integration.json").write_text(json.dumps(result, indent=2)+"\n")
        return result
    finally:
        os.chdir(before)
        os.environ.clear()
        os.environ.update(old)


def repeat_dependent():
    # Independent full control after an AppKit timing failure. Require
    # its own working directory. Never replace the first outcome.
    if work.name != "stock-repeat":
        raise RuntimeError("use an isolated AT_WORK ending in stock-repeat")
    folder.mkdir(parents=True, exist_ok=True)
    subprocess.run([sys.executable, "-B", "oracle/workspace.py"], cwd=root, check=True)
    inventory()
    result = suite("stock", "dependent", "exact-macos", [], ("--no-fail-fast",))
    (folder/"summary.json").write_text(json.dumps(result, indent=2)+"\n")
    return result["exit"]


if __name__ == "__main__":
    if sys.argv[1:] == ["repeat-dependent"]:
        sys.exit(repeat_dependent())
    checked = run()
    if checked["differences"]:
        raise RuntimeError(checked["differences"])
