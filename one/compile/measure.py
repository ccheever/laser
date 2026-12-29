"""How long a build takes, how much it leaves on the disk, and how much memory it needs: measure.py [ROUNDS] [N …]. The program is that of gen.py, with N functions of 11 lines each.

clean: nothing was built before. same: built again without a change. edit: a number in one function in the middle is another one. Each is the middle of all rounds, in seconds, and rounds go
through all tools in turn. The answers of all libraries are compared, too. Zig is without its traces and what debuggers need, as that is five times the work, and S has no such thing."""
import ctypes
import os
import random
import re
import shutil
import statistics
import subprocess as sp
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
LASER = HERE.parent.parent / "r" / "laser.py"
rust = lambda *more: lambda d: ["rustc", "--edition=2024", "--crate-type=cdylib", *more, "-o", d / "out.dylib", d / "big.rs"]
clang = lambda *more: lambda d: ["clang", "-shared", *more, "-o", d / "out.dylib", d / "big.c"]
zig = lambda mode: lambda d: ["zig", "build-lib", "-dynamic", "-O", mode, "-fstrip", "-fsingle-threaded", "--cache-dir", d / "kept", "--global-cache-dir", d.parent / "zig", f"-femit-bin={d / 'out.dylib'}", d / "big.zig"]
TOOLS = {
    "S, optimized": ("lsrr", lambda d: [sys.executable, "-B", LASER, "build", d / "big.lsrr", "-o", d / "out.dylib"]),
    "rustc -O": ("rs", rust("-O")),
    "rustc -O, incremental": ("rs", lambda d: rust("-O", "-C", f"incremental={d / 'kept'}")(d)),
    "rustc, debug, incremental": ("rs", lambda d: rust("-C", f"incremental={d / 'kept'}")(d)),
    "clang -O3": ("c", clang("-O3")),
    "clang -O0": ("c", clang("-O0")),
    "zig ReleaseSafe": ("zig", zig("ReleaseSafe")),
    "zig Debug": ("zig", zig("Debug")),
}


class Row(ctypes.Structure):
    _fields_ = [("id", ctypes.c_uint32), ("price", ctypes.c_uint32), ("qty", ctypes.c_uint32), ("active", ctypes.c_bool)]


def run(command, d):
    start = time.perf_counter()
    done = sp.run(["/usr/bin/time", "-l", *map(str, command)], cwd=d, env={**os.environ, "LASER_CACHE": str(d / "kept")}, capture_output=True, text=True)
    took = time.perf_counter() - start
    if done.returncode:
        sys.exit(f"{command}: {done.stderr[-2000:]}")
    return took, int(re.search(r"(\d+)  maximum resident", done.stderr)[1])


def answer(path):
    r = random.Random(1)
    rows, seen = (Row * 50)(*[Row(r.randrange(1 << 32), r.randrange(1000), r.randrange(1000), r.random() < 0.5) for _ in range(50)]), (ctypes.c_uint32 * 40)(*[r.randrange(1 << 32) for _ in range(40)])
    lib = ctypes.CDLL(str(path))
    lib.all.restype = ctypes.c_uint64
    return lib.all(rows, 50, seen, 40), hash(tuple(seen))


def much(path):
    return sum(p.stat().st_size for p in path.rglob("*") if p.is_file()) if path.is_dir() else path.stat().st_size


def main(rounds=3, sizes=(100, 1000, 5000)):
    print(f"{rounds} rounds. {os.uname().machine}, {os.cpu_count()} cores, load {os.getloadavg()[0]:.0f}")
    for n in sizes:
        with tempfile.TemporaryDirectory() as top:
            top, got, sizes_, answers = Path(top), {}, {}, {}
            sp.run([sys.executable, HERE / "gen.py", str(n), top], check=True)
            (top / "warm").mkdir()
            for name in TOOLS:                              # what a tool builds once for all programs isn't counted
                kind, command = TOOLS[name]
                shutil.copy(top / f"big.{kind}", top / "warm")
                run(command(top / "warm"), top / "warm")
            for turn in range(rounds):
                for k, (name, (kind, command)) in enumerate(TOOLS.items()):
                    d = top / f"{turn}_{k}"
                    d.mkdir()
                    shutil.copy(top / f"big.{kind}", d)
                    file, memory = d / f"big.{kind}", 0
                    for what in "clean", "same", "edit":
                        if what == "edit":
                            lines = file.read_text().split("\n")
                            i = next(i for i, line in enumerate(lines) if re.search(rf"\b(fn |uint64_t )[fg]{n // 2}\(", line))
                            i = next(i for i in range(i, len(lines)) if "price" in lines[i] and "sum +=" in lines[i])
                            lines[i] = re.sub(r"\+ (\d+)", lambda m: f"+ {int(m[1]) + 5 + turn}", lines[i])
                            file.write_text("\n".join(lines))
                        took, peak = run(command(d), d)
                        memory = max(memory, peak)
                        got.setdefault((name, what), []).append(took)
                        lib = shutil.copy(d / "out.dylib", d / f"{what}.dylib")
                        answers.setdefault((what, turn if what == "edit" else 0), set()).add(answer(lib))
                    sizes_[name] = much(d / "out.dylib"), much(d / "kept") if (d / "kept").exists() else 0, memory
                    shutil.rmtree(d)
            if any(len(x) > 1 for x in answers.values()) or answers["same", 0] == answers["edit", 0]:
                sys.exit(f"the answers are not the same: {answers}")
            print(f"\n{n} functions, {len((top / 'big.lsrr').read_text().splitlines())} lines of S\n\n| | clean | same | edit | library | kept | memory |\n|---|---:|---:|---:|---:|---:|---:|")
            for name in TOOLS:
                a, b, c = (statistics.median(got[name, w]) for w in ("clean", "same", "edit"))
                lib, kept, memory = sizes_[name]
                print(f"| {name} | {a:.2f} s | {b:.2f} s | {c:.2f} s | {lib / 1e6:.2f} MB | {kept / 1e6:.1f} MB | {memory / 1e6:.0f} MB |", flush=True)


main(*[int(sys.argv[1])] * (len(sys.argv) > 1), *[tuple(map(int, sys.argv[2:]))] * (len(sys.argv) > 2))
