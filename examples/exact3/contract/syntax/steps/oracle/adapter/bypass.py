"""One disposable Rust-answer substitution per parent-visible adapter entry.

The positive control and integration build never see the original bodies.
A compile error, panic elsewhere, or changed Rust answer cannot count as
a detection. Only the missing completed ABI call for that entry qualifies.
"""
import os
from pathlib import Path
import re
import shutil
import subprocess

root = Path(__file__).resolve().parents[1]
here = Path.cwd()
scratch = here / "bypass"
scratch.mkdir()
src = scratch / "src"
shutil.copytree("work/contract/syntax/src", src)
parser = src / "parser"
steps = parser / "steps.rs"
original = steps.read_text()
bridge = (root / "adapter/bridge.rs").read_text()
entries = {}
for m in re.finditer(r"pub\(super\) fn (\w+)\([^\n]*\{\s*self.k_steps\((\d+),", bridge):
    entries[int(m[2])] = m[1]
for m in re.finditer(r"pub(?:\(super\))? fn (\w+)\([^\n]*\{", bridge):
    if m[1] not in entries.values():
        entries[len(entries)] = m[1]
assert list(sorted(entries)) == list(range(9)) and len(set(entries.values())) == 9, entries
# Rename the original methods in the fault build only. Other parser
# methods continue calling the adapter for their own productions.
for stem in ["steps", "sounds", "layout_step", "media_session", "midi", "json"]:
    body = (Path("observed/parser") / (stem + ".rs")).read_text()
    for entry in entries.values():
        body = body.replace("fn " + entry + "(", "fn stock_" + entry + "(")
    path = parser / ("stock_steps.rs" if stem == "steps" else stem + ".rs")
    path.write_text(body)
with (src / "parser.rs").open("a") as out:
    out.write("\nmod stock_steps;\n")

deps = Path("cargo.args").read_bytes().decode().strip("\0").split("\0")
link = ["-L", str(here), "--extern", f"steps_ffi={here}/libmeasured.rlib"]
lib = scratch / "libbypass.rlib"
exe = scratch / "check"
for op, name in sorted(entries.items()):
    m = re.search(r"fn " + name + r"\(([^)]*)\)[^\n]*\{", original)
    args = [arg.split(":")[0].strip() for arg in m[1].split(",")]
    receiver = "self." if "self" in args[0] else "super::stock_steps::"
    if receiver == "self.":
        args.pop(0)
    call = receiver + "stock_" + name + "(" + ",".join(args) + ")"
    end = original.index("\n    }" if receiver == "self." else "\n}", m.end())
    steps.write_text(original[:m.end()] + "\n        " + call + original[end:])
    subprocess.run(["rustc", "--crate-name", "bypass", "--edition", "2021",
                    "--crate-type", "rlib", "--cfg", "steps_trace", "-Awarnings",
                    "-C", "panic=abort", str(src / "lib.rs"), *deps[:-4], *deps[-2:],
                    *link, "-o", str(lib)], check=True)
    subprocess.run(["rustc", "--edition", "2024", "-C", "panic=abort",
                    str(root / "generate.rs"), *deps, *link,
                    "--extern", f"adapted={lib}", "-o", str(exe)], check=True)
    result = subprocess.run([str(exe), "0"], cwd=scratch, capture_output=True)
    (scratch / f"{name}.log").write_bytes(result.stdout + result.stderr)
    assert result.returncode and f"missing K call for entry {op}\n".encode() in result.stderr, (
        name, result.stderr[:500])
    print("Rust-answer bypass refused", op, name, flush=True)
