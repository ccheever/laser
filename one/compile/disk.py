"""How much is on the disk after many builds: disk.py FUNCTIONS EDITS. The program is that of gen.py. After each edit, another number in some function, it is built again as people do it:
`laser.py build`, `cargo build` and `cargo build --release`. Counted is all that a tool leaves but for the library itself, in blocks of the disk, and the most there was while it worked."""
import os
import random
import re
import shutil
import subprocess as sp
import sys
import tempfile
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
LASER = HERE.parent.parent / "r" / "laser.py"


def size(d):
    n = 0
    for at, _, files in os.walk(d):
        for f in files:
            try: n += os.lstat(os.path.join(at, f)).st_blocks * 512
            except OSError: pass
    return n / 1e6


def main(n, edits):
    with tempfile.TemporaryDirectory() as top:
        top = Path(top); sp.run([sys.executable, HERE / "gen.py", str(n), top], check=True); marks = [k for k in (0, 1, 5, 10, 20, 50, 100, 200, 500) if k <= edits]
        print(f"{n} functions, {len((top / 'big.lsrr').read_text().splitlines())} lines of S\n\n| edits | " + " | ".join(map(str, marks)) + " | most while it worked |\n|---|" + "---:|" * (len(marks) + 1), flush=True)
        for name, kind, command in (("S, optimized", "lsrr", [sys.executable, "-B", LASER, "build", "big.lsrr", "-o", "out.dylib"]), ("cargo build", "rs", ["cargo", "build", "--offline"]), ("cargo build --release", "rs", ["cargo", "build", "--offline", "--release"])):
            d = top / name.replace(" ", ""); (d / "src").mkdir(parents=True); (d / "kept").mkdir(); (d / "temp").mkdir(); r, out, most, over = random.Random(1), [], [0], threading.Event()
            file = d / ("src/lib.rs" if kind == "rs" else "big.lsrr"); shutil.copy(top / f"big.{kind}", file)
            (d / "Cargo.toml").write_text('[package]\nname = "big"\nversion = "0.1.0"\nedition = "2024"\n[lib]\ncrate-type = ["cdylib"]\n')
            env = {**os.environ, "LASER_CACHE": str(d / "kept"), "TMPDIR": str(d / "temp"), "CARGO_TARGET_DIR": str(d / "kept")}

            def look():
                while not over.is_set(): most[0] = max(most[0], size(d / "kept") + size(d / "temp")); time.sleep(0.1)

            watch = threading.Thread(target=look); watch.start()
            for k in range(edits + 1):
                if k:
                    lines = file.read_text().split("\n"); i = r.choice([i for i, l in enumerate(lines) if "price" in l and "sum +=" in l])
                    lines[i] = re.sub(r"\+ (\d+)", lambda m: f"+ {r.randrange(1000)}", lines[i]); file.write_text("\n".join(lines))
                done = sp.run(command, cwd=d, env=env, stdin=sp.DEVNULL, capture_output=True, text=True)
                if done.returncode: sys.exit(done.stderr[-2000:])
                if k in marks: out.append(size(d / "kept") + size(d / "temp"))
            over.set(); watch.join()
            print(f"| {name} | " + " | ".join(f"{x:.1f} MB" for x in out) + f" | {most[0]:.0f} MB |", flush=True); shutil.rmtree(d)


main(*map(int, sys.argv[1:3]))
