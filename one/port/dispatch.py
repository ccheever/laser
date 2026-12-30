"""A fixed-index dispatch pilot. Run from any directory with Python 3.9+."""
import json
import os
from pathlib import Path
import platform
import statistics
import subprocess as sp
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
LASER = [sys.executable, "-B", str(HERE.parents[1] / "r/laser.py")]
COUNT = 1000
# @ref LLP 0068.036.006#trial — ordinary direct calls let the existing tools see the whole target set.
def expand(names):
    if not names or len(set(names)) != len(names) or any(not x.isascii() or not x.isidentifier() for x in names):
        raise ValueError("expected distinct nonempty identifiers")
    decls = "".join(f"extern fn {n}(x: u32) -> u32\n" for n in names)
    arms = "".join(f"\t\t{i}: return {n}(x)\n" for i, n in enumerate(names))
    return (decls + "pub fn route(index, x: u32) -> u32:\n"
            f"\tif index >= {len(names)}: return 0\n\tmatch index:\n" + arms + "\t\t_: return 0\n")


def run(*args, **kw):
    return sp.run(args, text=True, check=True, capture_output=True, timeout=70, **kw).stdout


def sources(folder):
    names = [f"item{i}" for i in range(COUNT)]
    (folder / "routes.lsr").write_text(expand(names))
    declarations = "".join(f"extern unsigned {n}(unsigned);\n" for n in names)
    (folder / "handlers.c").write_text("".join(
        f"unsigned {n}(unsigned x) {{return ((x ^ {i}u) * 33u) | 1u;}}\n" for i, n in enumerate(names)))
    (folder / "table.c").write_text(declarations +
        "static unsigned (*const items[])(unsigned)={" + ",".join(names) +
        "};\nunsigned ROUTE(unsigned i,unsigned x){return i<" + str(COUNT) + " ? items[i](x) : 0;}\n")
    (folder / "routes.rs").write_text(
        'extern "C" {\n' + "".join(f"fn {n}(x:u32)->u32;\n" for n in names) +
        '}\n#[no_mangle] pub unsafe extern "C" fn rust_route(i:u32,x:u32)->u32{match i{\n' +
        "".join(f"{i}=>{n}(x),\n" for i, n in enumerate(names)) + "_=>0}}\n")


def trial(folder):
    sources(folder)
    commands = {
        "laser": [*LASER, "build", "routes.lsr", "-o", "laser.o"],
        "c": ["clang", "-O3", "-DROUTE=table", "-c", "table.c", "-o", "c.o"],
        "c_copy": ["clang", "-O3", "-DROUTE=copy", "-c", "table.c", "-o", "c_copy.o"],
        "rust": ["rustc", "-O", "-C", "panic=abort", "--crate-type", "lib", "--emit", "obj", "routes.rs", "-o", "rust.o"],
    }
    env = dict(os.environ, LASER_CACHE=str(folder / "cache"))
    result = {"machine": platform.machine(), "platform": platform.platform(), "count": COUNT,
              "clang": run("clang", "--version").splitlines()[0], "rustc": run("rustc", "--version").strip(),
              "python": platform.python_version(), "commands": {}, "build_ms": {}, "object_bytes": {}}
    for name, cmd in commands.items():
        start = time.perf_counter_ns()
        run(*cmd, cwd=folder, env=env)
        result["build_ms"][name] = round((time.perf_counter_ns() - start) / 1e6, 2)
        result["commands"][name] = " ".join(["python3 -B r/laser.py"] + cmd[3:] if name == "laser" else cmd)
        result["object_bytes"][name] = (folder / (name + ".o")).stat().st_size
    run("clang", "-O3", "-DN=" + str(COUNT), HERE / "calls.c", "handlers.c",
        *(name + ".o" for name in commands), "-o", "bench", cwd=folder)
    # All four runners share the bodies, caller, inputs, unsigned overflow and fallback.
    result["ns_per_call"] = json.loads(run("./bench", cwd=folder))
    for mode, rounds in result["ns_per_call"].items():
        result[mode + "_median_paired_ratio_to_c"] = {
            arm: round(statistics.median(row[arm] / row['c'] for row in rounds), 4) for arm in commands}
    return result


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as temp:
        try:
            print(json.dumps(trial(Path(temp)), indent=2))
        except sp.CalledProcessError as problem:
            sys.exit(problem.stderr[:2500] or str(problem))
