"""Proof reports for a caller, including cases where local success has open dependencies."""
import os
import subprocess as sp
import sys
import tempfile
from pathlib import Path
from unittest.mock import patch

R = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(R))
import stops
from laser import CBMC
from explain import next_step, first_check
from names import INDEX, LONG

OPEN = """fn identity(n: u32) -> u32:
	gives result == n
	while n == 0:
		continue
	return n
fn left(n: u32) -> u32: return identity(n)
fn right(n: u32) -> u32: return identity(n)
pub fn both(n: u32) -> u32: return left(n) | right(n)
"""
RAW = """fn add3(a, b, c: u64) -> u64: return a +% b +% c
raw add3 arm64:
	add x0, x0, x1
	add x0, x0, x2
	ret
pub fn combined(a, b, c: u64) -> u64: return add3(a, b, c)
"""
CYCLE = """fn again(n: u32) -> u32:
	if n == 0: return 0
	return again(n - 1)
pub fn entry(n: u32) -> u32: return again(n)
"""


def run(folder):
    src = folder / "sample.lsrr"
    disk = R / "examples/storage/disk.lsrr"
    def check(path, *args, status=0):
        p = sp.run([sys.executable, "-B", R / "laser.py", "stops", path, *args],
                   capture_output=True, text=True, env=dict(os.environ, LASER_CACHE=str(folder / "cache")))
        assert p.returncode == status, (args, p.stdout, p.stderr)
        return p.stdout + p.stderr

    src.write_text(OPEN)
    check(src, status=1)
    all_ = check(src, "--explain", "both", status=1)
    assert "both (sample.lsrr:8)  local checks closed" in all_, all_
    assert all_.count("-> identity") == 1 and "assumes gives, open" in all_ and "show progress" in all_, all_
    part = check(src, "both", "--explain", "both")
    assert "both -> left -> identity" in part and "both -> identity" not in part, part
    assert "assumes gives, not selected" in part and "body visible" in part, part
    for args in [("--explain", "left"), ("left", "--explain", "both"), ("--explain", "missing")]:
        check(src, *args, status=2)
    # An earlier short path crosses a wall. The other branch uses the contract
    # directly in the proof, even when it takes an extra hop to reach it.
    for middle in ("identity", "deeper"):
        changed = OPEN.replace("fn left(n: u32) -> u32: return", "fn left(n: u32) -> u32:\n\tgives result == n\n\treturn")
        if middle == "deeper":
            changed = changed.replace("fn right(n: u32) -> u32: return identity(n)",
                "fn deeper(n: u32) -> u32: return identity(n)\nfn right(n: u32) -> u32: return deeper(n)")
        src.write_text(changed)
        diamond = check(src, "both", "--explain", "both")
        line = next(line for line in diamond.splitlines() if "-> identity" in line)
        assert "both -> right" in line and "assumes gives" in line and "downstream" not in line, diamond
    src.write_text("""fn hidden(n: u32) -> u32: return n
fn wall(n: u32) -> u32:
	gives result == n
	return hidden(n)
pub fn entry(n: u32) -> u32: return wall(n)
""")
    for only in ([], ["entry"]):
        wall = check(src, *only, "--explain", "entry")
        assert "assumes gives" in wall, wall
        line = next(line for line in wall.splitlines() if "-> hidden" in line)
        assert "downstream only" in line and "body visible" not in line, wall
    src.write_text(RAW)
    raw = check(src, "--explain", "combined")
    assert "combined -> add3" in raw and "raw implementation assumed" in raw, raw
    src.write_text(CYCLE)
    cycle = check(src, "--explain", "entry", status=1)
    assert cycle.count("-> again") == 1 and "open (" in cycle, cycle
    foreign = check(disk, "--explain", "live")
    assert "live -> replace[host] -> host -> file_step" in foreign and "foreign implementation assumed" in foreign, foreign
    pure = check(disk, "--explain", "replay").partition("One path per function")[2]
    assert "replay -> replace[model] -> model" in pure and "file_step" not in pure and "body opaque" in pure, pure
    # A deterministic empty solver result exercises the timeout path without a timing race.
    src.write_text(OPEN)
    from contextlib import redirect_stdout
    from io import StringIO
    with patch.object(stops, "known", return_value=(None, False)) as asked, redirect_stdout(StringIO()) as out:
        assert stops.stops(CBMC, src, ["both"], [], 3, explain="both")
    assert asked.call_count == 1 and "retry with --seconds 9" in out.getvalue(), out.getvalue()
    assert "no answer" in next_step({"late": [[1]], "open": [[1]]}, 3)
    index, loop = [str((INDEX << 24) + 8)], [str((LONG << 24) + 2)]
    mixed = {"late": [loop], "open": [loop, index]}
    assert first_check(mixed) == index and "check the index" in next_step(mixed, 3)
    print("Proof paths, stored answers, entry selection, cycles, opaque calls, raw, extern and timeout passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        run(Path(folder))
