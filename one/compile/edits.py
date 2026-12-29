"""Compare equal edits to Ibex 6S f3e78e5. Pass the path to its s/ directory."""
import hashlib
import itertools
import os
from pathlib import Path
import random
import shutil
import statistics
import subprocess as sp
import sys
import tempfile
import time

R = Path(__file__).resolve().parents[2] / "r"


def prepare(directory, target):
    target.mkdir()
    for name in ("ibex", "cage", "dict", "digits", "forms", "heap", "loop", "ops", "props", "with"):
        src = directory / (name + ".lsrr")
        if src.exists():
            shutil.copy(src, target)
    # This revision predates the diagnostic for arithmetic next to a shift.
    for name, sums in [("heap", ("at + n - 1", "size + 127", "p + n")),
                       ("loop", ("s.pc +% size -% CODE", "bytes +% 7", "(high_of(m.h, s, 0) <<% low(m.h, s, 0)) +% 7"))]:
        p = target / (name + ".lsrr")
        text = p.read_text()
        for expr in sums:
            text = text.replace(expr + " >>", "(" + expr + ") >>")
        p.write_text(text)
    return target / "ibex.lsrr"


def compare(d, source):
    edit = source.with_name("digits.lsrr")
    original = edit.read_text()
    assert '"NaN"' in original
    modes = ("plain", "bytecode", "session")
    env = {m: dict(os.environ, LASER_CACHE=str(d / m)) for m in modes}
    # Give the bytecode arm its own adjacent checked hashes. All three modes
    # still have access to the interpreter's normal standard library cache.
    for e in env.values():
        e.pop("PYTHONPYCACHEPREFIX", None)
    warm = d.resolve() / "warm" / "r"
    shutil.copytree(R, warm, symlinks=True, ignore=shutil.ignore_patterns("__pycache__", ".lake"))
    checker = Path("blocks/.lake/build/bin/blocks")
    if (R / checker).exists():
        (warm / checker).parent.mkdir(parents=True)
        shutil.copy2(R / checker, warm / checker)
    sp.run([sys.executable, "-m", "compileall", "-q", "--invalidation-mode", "checked-hash", "-l", warm],
           env=env["bytecode"], check=True)
    # Check the exact import path. On macOS /var and /private/var can
    # otherwise name different bytecode caches for the same source.
    probe = sp.run([sys.executable, "-v", "-B", warm / "laser.py", "--help"],
                   env=dict(env["bytecode"], LASER_CACHE=str(d / "probe")), capture_output=True, text=True, check=True)
    if not any("code object from" in line and "program." in line and ".pyc" in line for line in probe.stderr.splitlines()):
        raise RuntimeError("the bytecode compiler was not actually warm")
    start = time.perf_counter()
    with sp.Popen([sys.executable, "-B", Path(__file__).resolve().with_name("session.py"), source, "-o", d / "session.o"],
                  stdin=sp.PIPE, stdout=sp.PIPE, text=True, env=env["session"]) as session:
        def build(mode):
            t = time.perf_counter()
            if mode == "session":
                session.stdin.write("build\n")
                session.stdin.flush()
                answer = session.stdout.readline()
                if answer != "done 0\n":
                    raise RuntimeError(answer)
            else:
                tool = warm if mode == "bytecode" else R
                sp.run([sys.executable, "-B", tool / "laser.py", "build", source, "--parts", "-o", d / (mode + ".o")],
                       check=True, env=env[mode])
            return round((time.perf_counter() - t) * 1000)

        if session.stdout.readline() != "ready\n":
            raise RuntimeError("session failed to start")
        print("session startup ms", round((time.perf_counter() - start) * 1000))
        print("milliseconds", *modes)
        print("first", *[build(m) for m in modes])
        samples = []
        for i, order in enumerate(list(itertools.permutations(modes)) * 2):
            edit.write_text(original.replace('"NaN"', f'"{i:03d}"', 1))
            row = {m: build(m) for m in order}
            if len({hashlib.sha256((d / (m + ".o")).read_bytes()).digest() for m in modes}) != 1:
                raise RuntimeError(f"objects differ after edit {i}")
            samples.append([row[m] for m in modes])
            print(i, *samples[-1], flush=True)
        print("session RSS in KiB", sp.check_output(["ps", "-o", "rss=", "-p", str(session.pid)], text=True).strip())
        session.stdin.close()
    print("median", *map(statistics.median, zip(*samples)))
    rng = random.Random(123)
    for i, j in [(0, 1), (1, 2)]:
        def gain(rows):
            return round(100 * (1 - statistics.median(r[j] for r in rows) / statistics.median(r[i] for r in rows)), 1)
        values = sorted(gain(rng.choices(samples, k=len(samples))) for _ in range(5000))
        print(modes[i], "to", modes[j], "saving %", gain(samples), "paired interval", values[124], values[4874])
    for m in modes:
        print(m, "S cache bytes", sum(p.stat().st_size for p in (d / m).rglob("*") if p.is_file()))


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        compare(Path(tmp), prepare(Path(sys.argv[1]), Path(tmp) / "input"))
