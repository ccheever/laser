"""Changes that a function doesn't read. Does its question stay the same?

    python3 -B one/meets/pairs.py [--cut OTHER_CUT.py]

After each of them a cut question should have the text that it had before. Where it is new, a merge asks something that it needn't ask. That is never wrong, only slower. All but the first
are finds of Opus 5.6 from the attack of 31 December 2026, or what it compared them with."""
import importlib.util
import os
import sys
import tempfile
import zlib
from pathlib import Path

os.environ.setdefault("LASER_CACHE", tempfile.mkdtemp())
HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[1] / "r")]
from questions import questions  # noqa: E402

STATE = """record Mark: at, len: u32
record State:
	turn, score: u32
	log: u8[+]
fn step(edit s: State) -> u32:
	s.turn +%= 1
	return s.turn
fn length(m: Mark) -> u32: return m.len
"""
MARKS = STATE.replace("\tturn, ", "\tmarks: Mark[+]\n\tturn, ")
LENDS = """record State: turn, score: u32
record Mark: at, len: u32
fn fill(edit xs: Mark[+], n: u32):
	gives each x in xs: x.len == 0
	xs.cut(0)
	for i in 0..<n % 9:
		keep each x in xs: x.len == 0
		xs.add(Mark(at: i, len: 0))
fn step(edit s: State) -> u32:
	var marks: Mark[+]
	fill(edit marks, s.turn)
	s.turn +%= marks.len
	return s.turn
"""
LOOKS = """record State: turn, score: u32
fn is_over(s: State) -> bool: return s.turn > 9
fn step(edit s: State):
	if is_over(s): return
	s.turn += 1
"""
COUNTS = """record State:
	turn, score: u32
	log: u8[+]
fn ends(s: State) -> u32:
	var n: u32 = 0
	for c in s.log: n +%= u32(c)
	return n
fn step(edit s: State):
	if ends(s) == 0: return
	s.turn +%= 1
"""
LOADS = """record Config: size, depth: u32
fn load(n: u32) -> Config:
	var c = Config(size: 0, depth: 0)
	for i in 0..<n % 9:
		c.size = i
		c.depth = n
	return c
fn step(n: u32) -> u32: return load(n).depth
"""
FACTS = """record Doc:
	nodes: u32[+]
	marks: u32[+]
	n: u32
	each x in nodes: x < n
fn step(d: Doc, i: u32) -> u32:
	needs i < d.nodes.len
	return d.nodes[i]
"""
NAMES = """record State: turn, score: u32
record App:
	state: State
	n: u32
record Event: state, player: u32
fn kind_of(e: Event) -> u32: return e.state
fn step(edit a: App, e: Event) -> u32:
	edit s = a.state
	s.turn = kind_of(e)
	return s.turn
"""
MORE, FACT = ("turn, score: u32", "turn, score, level: u32"), "\teach x in nodes: x < n\n"
PAIRS = [
    ("one word more in the shared record", STATE, [MORE]),
    ("a list more, in front of the others", STATE, [("\tturn, ", "\tmarks: Mark[+]\n\tturn, ")]),
    ("one word more in what the first list holds", MARKS, [("at, len: u32", "at, len, more: u32")]),
    ("one word more, and the function lends a list of its own", LENDS, [MORE]),
    ("one word more, and the function calls one that only looks", LOOKS, [MORE]),
    ("one word more, and the function calls one that only looks and has a loop", COUNTS, [MORE]),
    ("one word more in front of what is read, in what a function hands back", LOADS, [("size, depth: u32", "size, extra, depth: u32"), ("size: 0, ", "size: 0, extra: 0, ")]),
    ("the same at the end", LOADS, [("size, depth: u32", "size, depth, extra: u32"), ("depth: 0)", "depth: 0, extra: 0)")]),
    ("one fact more in front of the one that is read", FACTS, [(FACT, "\teach m in marks: m < 7\n" + FACT)]),
    ("the same behind it", FACTS, [(FACT, FACT + "\teach m in marks: m < 7\n")]),
    ("one word more, and another record has a field of the name that leads there", NAMES, [MORE]),
    ("the same with another name", NAMES.replace("record Event: state", "record Event: what").replace("e.state", "e.what"), [MORE]),
]

if __name__ == "__main__":
    spec = importlib.util.spec_from_file_location("tried", sys.argv[sys.argv.index("--cut") + 1] if "--cut" in sys.argv else HERE / "cut.py")
    tried = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(tried)

    def asked(text):
        with tempfile.TemporaryDirectory() as d:
            Path(d, "pair.lsr").write_text(text)
            t = zlib.decompress(questions(str(Path(d, "pair.lsr")), 1)["step"]).decode()
        return t, tried.cut(t)
    many = [0, 0]
    for what, text, changes in PAIRS:
        after = text
        for a, b in changes:
            assert after.count(a) == 1, (what, a)
            after = after.replace(a, b)
        new = [x != y for x, y in zip(asked(text), asked(after))]
        many = [n + x for n, x in zip(many, new)]
        print(f"{what}: whole {'new' if new[0] else 'the same'}, cut {'new' if new[1] else 'the same'}")
    print(f"{len(PAIRS)} changes that the function doesn't read. The whole question is new after {many[0]} of them, and the cut one after {many[1]}")
