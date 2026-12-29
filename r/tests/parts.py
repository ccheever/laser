"""`build -o x.o --parts`: does it do what the whole one does, and is what didn't change kept? And `--notes`: does each kind of build say what `note` says, and none without it?"""
import os
import subprocess as sp
import sys
import tempfile
from pathlib import Path

LASER = Path(__file__).resolve().parents[1] / "laser.py"
PROGRAM = """use map
use text
record Shop:
	names: u8[+]
	n: u32
""" + "".join(f"""fn step{i}(edit s: Shop, x: u32) -> u32:
	var all = x
	for k in 0..<x & 7: all = all *% {i * 2 + 3} +% k
	s.n +%= all & 15
	return all ^ {i}
""" for i in range(24)) + """pub fn go(edit out: u8[64], x: u32) -> u32:
	var s: Shop
	var m: Map[u32, u32]
	var y = x
""" + "".join(f"\ty = step{i}(edit s, y)\n\tm.set(y, {i})\n" for i in range(24)) + """	s.names.add_number(y)
	note "y is", y
	out[0..<s.names.len] = s.names
	return m.get_or(y, 9) + s.n
"""
MAIN = """#include "p.h"
#include <stdio.h>
int main(void) { uint8_t out[64] = {0}; for (uint32_t x = 0; x < 50; x++) { uint32_t n = go(out, x * 77); printf("%u %.20s\\n", n, (char *)out); } }
"""
bad = []


def laser(*args, d, units="300,1500,4000,1000"):
    done = sp.run([sys.executable, "-B", str(LASER), *map(str, args)], cwd=d, capture_output=True, text=True, env={**os.environ, "LASER_CACHE": str(Path(d, "cache")), "LASER_UNITS": units})
    if done.returncode:
        sys.exit(f"{' '.join(map(str, args))}: {done.stdout}{done.stderr}")


def says(d, name):
    """What a program with this library prints, and what it says beside that."""
    done = sp.run(["clang", "-w", "-I", str(LASER.parent), "-I", d, "-o", "main", "main.c", name], cwd=d, capture_output=True, text=True)
    if done.returncode:
        sys.exit(done.stderr)
    done = sp.run([str(Path(d, "main"))], cwd=d, capture_output=True, text=True)
    return done.stdout, done.stderr


with tempfile.TemporaryDirectory() as d:
    p, there = Path(d, "p.lsrr"), lambda: {x.name for x in Path(d, "cache").glob("*.o")}
    p.write_text(PROGRAM)
    laser("build", p, "-o", "p.h", d=d)
    Path(d, "main.c").write_text(MAIN)
    laser("build", p, "-o", "whole.o", d=d)
    laser("build", p, "-o", "parts.o", "--parts", d=d)
    want, quiet = says(d, "whole.o")
    if quiet or says(d, "parts.o") != (want, ""):
        bad.append("the parts do something else than the whole, or a note speaks without --notes")
    many, was = len(there()), there()
    for i in 3, 11, 20:                                     # one function that calls no other one
        p.write_text(PROGRAM.replace(f"all ^ {i}\n", f"all ^ {i + 100}\n"))
        laser("build", p, "-o", "parts.o", "--parts", d=d)
        new, was = len(there() - was), was | there()
        laser("build", p, "-o", "whole.o", d=d)
        if not 0 < new <= 3 or many < 6:
            bad.append(f"after a change to one function {new} of {many} units were compiled")
        if says(d, "parts.o") != says(d, "whole.o") or says(d, "whole.o")[0] == want:
            bad.append("after a change the parts do something else than the whole")
    p.write_text(PROGRAM)
    for name, more in ("n.o", ()), ("n.o", ("--parts",)), ("n.c", ()), ("n.dylib", ()):
        laser("build", p, "-o", name, *more, "--notes", d=d)
        out, said = says(d, name)
        if out != want or said.count("y is") != 50:
            bad.append(f"{name} {' '.join(more)} --notes: {said.count('y is')} of 50 notes, and it prints {'the same' if out == want else 'something else'}")
print(*bad, sep="\n", end="\n" * bool(bad))
print(f"{many} units, {len(bad)} mistakes")
sys.exit(bool(bad))
