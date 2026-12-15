"""Overlay only the selected production modules in a fresh GPU workspace."""
from pathlib import Path
import re
import shutil


def overlay(tree, modules):
    metal = tree / "metal"
    for path in Path("oracle/adapter").glob("*.rs"):
        dst = metal / "src" / path.name
        if path.name == "memory.rs":
            dst.write_text(dst.read_text().split("fn object(")[0] + path.read_text())
        else:
            shutil.copyfile(path, dst)
    script = metal / "build.rs"
    links = ['    println!("cargo:rustc-link-search=native={}", env!("GM_WORK"));']
    for name in modules:
        links += [f'    println!("cargo:rustc-link-lib=static=gm_{name}");',
                  f'    println!("cargo:rerun-if-changed={{}}/libgm_{name}.a", env!("GM_WORK"));']
    script.write_text(script.read_text().replace("fn main() {","fn main() {\n"+"\n".join(links)))


def counts(output):
    parts = re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored", output)
    assert parts and "test result: FAILED" not in output
    return dict(zip(["passed","failed","ignored"],[sum(map(int, ns)) for ns in zip(*parts)]))


def integrate(tree, modules, cargo, run, only=False):
    overlay(tree, modules)
    args = ["--lib","ffi::presentation_tests"] if only else ["--no-fail-fast"]
    metal = run(cargo(tree, *args), "metal.log")
    results = {"metal":counts(metal)}
    assert "ffi::presentation_tests::late_handlers_keep_arrival_order_and_cannot_answer_twice ... ok" in metal
    if not only:
        painter = run(["cargo","test","--offline","--locked","--manifest-path",tree/"Cargo.toml",
                       "-p","exact-gpu-painter","--no-fail-fast"], "painter.log")
        assert "real_metal_memory_with_glyphs_blur_and_two_active_slots_stays_within_12_mib ... ok" in painter
        results["painter"] = counts(painter)
    return results
