"""Do LLVM's mistakes of LLP 0068.007.000 hit safe Rust, and the same functions in Laser? python3 -B one/clang/check.py, with `rustc` and `clang` on the PATH.

Rust is held against itself without optimization, and Laser against C without optimization."""
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
LASER = HERE.parent.parent / "r" / "laser.py"


def ran(*how, **more):
    done = sp.run(how, capture_output=True, text=True, timeout=300, **more)
    if done.returncode:
        sys.exit(f"{' '.join(map(str, how))}: {done.stderr[-2000:]}")
    return done.stdout


with tempfile.TemporaryDirectory() as d:
    print(", ".join(x for x in ran("rustc", "--version", "--verbose").split("\n") if x.split(":")[0] in ("host", "release", "LLVM version")))
    said = {}
    for o in "0123s":
        ran("rustc", "--edition", "2024", "-A", "warnings", "-C", "debug-assertions=off", "-C", f"opt-level={o}", "-o", f"{d}/o{o}", HERE / "safe.rs")
        said[o] = ran(f"{d}/o{o}").strip().split("\n")
    names = [x.split(" ")[0] for x in said["0"]]
    for f in dict.fromkeys(names):
        bad = {o: sum(x != y for n, x, y in zip(names, said["0"], said[o]) if n == f) for o in "123s"}
        print(f"  {f}: {'  '.join(f'-C opt-level={o} {n}' for o, n in bad.items())}  wrong of {names.count(f)}")
    ran(sys.executable, "-B", LASER, "build", HERE / "same.lsr", "-o", f"{d}/same.h")
    ran(sys.executable, "-B", LASER, "build", HERE / "same.lsr", "-o", f"{d}/same.o")
    ran("clang", "-w", "-O0", "-I", d, "-o", f"{d}/same", HERE / "same.c", f"{d}/same.o")
    print(f"the same in Laser: {ran(f'{d}/same').strip()}")
