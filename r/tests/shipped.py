"""Do the laws hold for what ships, too? python3 -B tests/shipped.py [FILE ...]

`ask` and `prove` look at what was written, and here and there something else ships in its place: a table for a `match`, a jump from one arm to the next.
This asks every law in these folders both ways, and both have to say the same."""
import contextlib
import io
import os
import re
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
ON_THE_WAY = """fn hundred(edit y: u32) -> u32[2]:
	y += 100
	return [y, y]
fn some(c: u8, edit y: u32) -> u32:
	match c:
		0..<10: return hundred(edit y).len
		10..<20: return 5
		_: return 3
law some_adds(c: u8):
	var y: u32
	assert some(c, edit y) == (2 if c < 10 else 5 if c < 20 else 3) and y == (100 if c < 10 else 0)
"""


def told(path, ships, seconds):
    """What `ask` says about each law, and how often something else ships."""
    import laser
    others, source = [0], laser.source
    if ships:
        def as_shipped(g, laws):
            text = source(g, laws)
            others[0] += text.count("#ifdef SHIP")
            return text.replace("#ifdef SHIP", "#if 1")
        laser.source = as_shipped
    out = io.StringIO()
    argv, sys.argv = sys.argv, ["laser.py", "ask", str(path), "--seconds", str(seconds)]
    try:
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            laser.main()
    finally:
        sys.argv, laser.source = argv, source
    said = {m[1]: "fine" if re.match("always|not found", m[2]) else re.sub(r" \(.*", "", m[2]) for m in re.finditer(r"^(\w+): (.*)", out.getvalue(), re.M)}
    return said, others[0], out.getvalue()


def both(path):
    for seconds in (0.1, 3):                                # `ask` guesses, so one of the two may just not have found it yet. What really differs still does with more time
        (a, _, x), (b, n, _) = told(path, False, seconds), told(path, True, seconds)
        if a == b:
            break
    return path, n, len(a), [f"{k}: written {a.get(k)}, shipped {b.get(k)}" for k in sorted(a.keys() | b.keys()) if a.get(k) != b.get(k)] or ([] if a else [x[-300:]])


def main():
    names = [x for x in sys.argv[1:] if x[:2] != "--"]
    with tempfile.TemporaryDirectory() as d:
        table = Path(d, "on_the_way.lsrr")
        table.write_text(ON_THE_WAY)
        files = [Path(x) for x in names] or [table, *sorted(f for at in ("tests", "examples", "std", "control") for f in (HERE.parent / at).rglob("*.lsrr") if re.search(r"^law ", f.read_text(), re.M) and f.name != "tasks.lsrr")]      # that one has mistakes that show in some orders of its tasks, and what ships has one order
        with ProcessPoolExecutor(min(6, os.cpu_count())) as pool:
            got = list(pool.map(both, files))
    for path, _, _, bad in got:
        for x in bad:
            print(f"{path.name}: {x}")
    print(f"{sum(k for *_, k, _ in got)} laws in {len(got)} files, {sum(n for _, n, *_ in got)} places where something else ships, {sum(map(len, (bad for *_, bad in got)))} differ")
    return any(bad for *_, bad in got)


if __name__ == "__main__":
    sys.exit(main())
