"""`with m.hold(x):` in a build that goes on from the one before: whoever changes how `hold` is undone changes all blocks that begin with it, also if nothing else is other than before."""
import os
import subprocess as sp
import sys
import tempfile
from pathlib import Path

TOOL = Path(__file__).resolve().parent.parent / "laser.py"
CAGE = """record Cage: top, other: u32
fn held(m: Cage) -> u32: return m.top
fn other(m: Cage) -> u32: return m.other
fn drop(edit m: Cage, was: u32): m.top = was
fn back(edit m: Cage, was: u32): m.top = was +% 1
fn hold(edit m: Cage, x: u32):
	undone by drop(held)
	m.top +%= x
"""
MAIN = """use cage
pub fn one(edit m: Cage, x: u32) -> u32:
	with m.hold(x): return m.top
pub fn two(edit m: Cage, x: u32) -> u32:
	with hold(edit m, x):
		if x > 3: return 1
	return m.top
""" + "".join(f"pub fn far{i}(x: u32) -> u32: return x *% {i}\n" for i in range(9))


def built(at, cache):
    p = sp.run([sys.executable, "-B", TOOL, "build", at / "main.lsrr", "-o", at / "out.c"], capture_output=True, text=True, env={**os.environ, "LASER_CACHE": str(cache)})
    return (at / "out.c").read_text() if not p.returncode else p.stderr


bad = 0
with tempfile.TemporaryDirectory() as d:
    d = Path(d)
    (d / "main.lsrr").write_text(MAIN)
    for i, (a, b) in enumerate([("", ""), ("drop(held)", "back(held)"), ("back(held)", "back(other)"), ("	undone by back(other)\n", ""), ("	m.top +%= x", "	undone by drop(held)\n	m.top +%= x"), ("drop(held)", "nobody(held)"), ("nobody", "drop")]):
        CAGE = CAGE.replace(a, b)
        (d / "cage.lsrr").write_text(CAGE)
        kept, new = built(d, d / "kept"), built(d, d / f"new{i}")
        if kept != new or ("undone by" in CAGE and "nobody" not in CAGE) != ("f_one" in new):
            bad += 1
            print(f"after `{a}` became `{b}`, a build that goes on from the one before says something else:\n{kept[:600]}\n\n{new[:600]}")
    # Only the lines have moved, and the names in what ships must not say so.
    for i, more in enumerate(("", "// one more line\n", "record Other: x: u32\nfn held(o: Other) -> u32: return o.x\n")):
        (d / "main.lsrr").write_text(more + MAIN)
        kept, new = built(d, d / "moves"), built(d, d / f"moved{i}")
        if kept != new or "f_one" not in new:
            bad += 1
            print(f"after `{more}` came in front, a build that goes on from the one before says something else:\n{kept[:600]}\n\n{new[:600]}")
    # Two files have a `hold`, and each is undone by its own. The type of what stands in front of the dot says which one is meant.
    (d / "ring.lsrr").write_text("""record Ring: n: u32
fn hold(edit r: Ring, x: u32):
	undone by unset
	r.n +%= x
fn unset(edit r: Ring): r.n = 0
""")
    (d / "cage.lsrr").write_text("""record Cage: top: u32
fn held(m: Cage) -> u32: return m.top
fn drop(edit m: Cage, was: u32): m.top = was
fn hold(edit m: Cage, x: u32):
	undone by drop(held)
	m.top +%= x
""")
    (d / "main.lsrr").write_text("""use cage
use ring as r
record Both: cage: Cage, ring: r_Ring
type Mine = Cage
fn new() -> Cage: return Cage(top: 4)
fn unwritten(edit b: Both, edit mine: Mine) -> u32:
	var m = Cage()
	var n = new()
	edit c = b.cage
	edit q = b.ring
	with m.hold(1), n.hold(2), c.hold(3), q.hold(4), mine.hold(5): return m.top + 10 * n.top + 100 * c.top + 1000 * q.n + 10000 * mine.top
fn typed(edit m: Cage, edit r: r_Ring) -> u32:
	with m.hold(1), r.hold(2), m.hold(4): return m.top + 10 * r.n
fn in_record(edit b: Both) -> u32:
	with b.cage.hold(1), b.ring.hold(2): return b.cage.top + 10 * b.ring.n
law each_its_own():
	var b: Both
	var mine: Cage
	assert unwritten(edit b, edit mine) == 54361 and mine.top == 0 and b.cage.top == 0 and b.ring.n == 0
	b.cage.top = 100
	assert typed(edit b.cage, edit b.ring) == 125 and b.cage.top == 100 and b.ring.n == 0
	assert b.in_record() == 121 and b.cage.top == 100 and b.ring.n == 0
	with b.ring.hold(3): assert b.ring.n == 3
	assert b.ring.n == 0
""")
    # In a function for any type that is only clear once it is called.
    (d / "wrap.lsrr").write_text("fn wrap(edit m: T) -> u32:\n\twith m.hold(1): return 1\n")
    for i, more in enumerate(("", "use ring as r\npub fn both(edit m: Cage, edit r: r_Ring) -> u32: return wrap(edit m) +% wrap(edit r)\n")):
        all_ = (d / "main.lsrr").read_text()
        (d / "main.lsrr").write_text("use cage\nuse wrap\npub fn one(edit m: Cage) -> u32: return wrap(edit m)\n" + more)
        kept, new = built(d, d / "wraps"), built(d, d / f"wrap{i}")
        (d / "main.lsrr").write_text(all_)
        if kept != new or "f_drop" not in new or ("f_ring__unset" in new) != bool(more):
            bad += 1
            print(f"wrap, {i}:\n{kept[:600]}\n\n{new[:600]}")
    p = sp.run([sys.executable, "-B", TOOL, "check", d / "main.lsrr"], capture_output=True, text=True, env={**os.environ, "LASER_CACHE": str(d / "kept")})
    if p.returncode or "each_its_own: always" not in p.stdout:
        bad += 1
        print(p.stdout + p.stderr)
sys.exit(bad > 0)
