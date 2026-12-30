"""`laser.py help`: questions that authors really had find the line that answers them, in the words of the authors, and no answer is long. And what stands on the first page is so. LLP 0068.040.000."""
import re, subprocess as sp, sys, tempfile
from importlib.util import module_from_spec, spec_from_file_location
from pathlib import Path

HERE = Path(__file__).resolve().parent
R = HERE.parent
TOOL = R / "laser.py"
spec = spec_from_file_location("laser_help", R / "help.py")          # by its path, as this file has the same name
asker = module_from_spec(spec)
spec.loader.exec_module(asker)

ENOUGH, LONGEST, PAGE = 32, 250, 3813
FIRST = {                                                   # what is asked, and what the first piece of the answer has to say
    "elif": "`else if x:`", "struct": "`record P:`", "Vec": "`T[+]`: `xs.add(x)`", "unsafe": "every check stays", "malloc": "gives it back when its name ends", "print": '`note "x", x`',
    "HashMap": "`Map[K, V]`", "restrict": "nothing to write", "wrapping_add": "`+% -% *% <<%`", "Option": "`u32 or Missing`", "memcpy": "`xs[a..+n] = ys[b..+n]`", "panic": "`assert false`",
    "add_all": "`xs.add_all(some)`", "trailing": "`trailing(x)` (zeros", "Map": "record Map[K, V]:", "u32x4": "vectors of 64, 128, 256 and 512 bits", "guess": "`guess", "needs": "whoever calls it makes sure of this", "keep": "so before every turn", "try": "hands a failure on", "to_u64": "fn to_u64(text: u8[]) -> u64 or NotANumber:",
    "sort by key": "`sort_by(edit xs, key)`", "swap two elements": "`xs[i] = xs[j]`", "how do I read a file": "`extern fn`", "--old": "--old OLD", "wanted u32, found u64": "`u32(x)`",
}
HABITS = """const N = 4
sum K: A, B
sum Command: Go, Wrong(why: u32)
record P:
	a, b: u32
record Found:
	at, value: u32
fn found(at, value: u32) -> Found:
	return Found(at:, value:)
fn wrong(x: u32) -> Command: return Command.Wrong(why: x)
fn many(n, x: u32) -> u32[+]:
	var xs: u32[+]
	for i in 0..<n: xs.add(x)
	return xs
fn backwards(xs: u32[]) -> u32:
	let n = xs.len
	var y: u32 = 0
	for i in 0..<n: y +%= xs[n - 1 - i]
	if n == 0: return y
	read rest = xs[1..<xs.len]
	return y +% rest.len
fn emptied(edit xs: u32[+]) -> u32:
	var i: u32 = 0
	while xs.len > 0:
		i += 1
		xs.cut(xs.len - 1)
	while true:
		if i > N: return i
		i += 1
fn which(x, y, a: bool) -> u32:
	if a and y or not x: return 1
	else if x: return 2
	return 3
fn number(k: K) -> u32:
	match k:
		A: return 1
		B: return 2
pub fn go(x: u64, c: u8, a: bool) -> u32:
	note "too small", x
	note "x", x
	var y: u32 = 0
	y = 1 if a else 2
	read s = "abc"
	if c == 'a': return s.len
	if x < 1000: y = u32(x)
	return u32(min(x, y))
"""


def laser(*args, cwd=HERE):
    done = sp.run([sys.executable, "-B", TOOL, *args], cwd=cwd, capture_output=True, text=True, stdin=sp.DEVNULL)
    return done.returncode, done.stdout, done.stderr


def questions():
    """How many find their line, and what is wrong with the others."""
    all_, bad = asker.pieces(), []
    asker.pieces = lambda: all_                             # read once, and not for each question
    ask = asker.answer
    lines = [x.split("\t") for x in (HERE / "questions.tsv").read_text().split("\n") if x and x[0] != "#"][1:]
    found, missed = {"test": 0, "apart": 0}, []
    for kind, asked, line, where, *_ in lines:
        got, line = ask(asked), asker.flat(line)
        if line in asker.flat(got):
            found[kind] += 1
        elif kind == "test":
            gone = "" if any(line in asker.flat(" ".join(x.text) + " " + x.code) for x in all_) else ", and nothing says that any more"
            missed.append(f"{asked}: not told of: {line} ({where}{gone})")
        if (n := len(got.split())) > LONGEST:
            bad.append(f"{asked}: an answer of {n} words")
    print(f"{found['test']} of the 40 questions find their line, and {found['apart']} of the 20 that were kept apart: 11, when they were first asked")
    if found["test"] < ENOUGH:
        bad += [f"{ENOUGH} of the 40 questions have to find their line", *missed]
    own = [(x.head, x.code.split("\n")[0]) for x in all_ if x.path.startswith("std/") and x.at > 1]
    for asked, want in [*FIRST.items(), *own]:
        got = ask(asked)
        told = re.split(r"(?m)^(?=\S+:\d+ \()", got)[1:]    # each piece begins with where it stands
        if asker.flat(want) not in asker.flat(" ".join(told[:1] if asked in FIRST else told)):
            bad.append(f"help {asked}: wanted {want} and got\n{got}")
        if (n := len(got.split())) > LONGEST:
            bad.append(f"help {asked}: {n} words")
    if len(own) < 60:
        bad.append(f"only {len(own)} names of the library are found")
    if "Nothing here says xyzzy" not in ask("xyzzy") or "length" not in ask("lenght") or len(asker.subjects()) > 10:
        bad.append("a word that is nowhere is told of, with one that is like it, and `help` alone is ten lines")
    if (n := len(ask(" ".join(f"word{i} lenght{i}" for i in range(400))).split())) > LONGEST:
        bad.append(f"somebody puts in a long text, and gets {n} words")
    return bad


def first_page():
    """All that is a whole program builds, the mistake on the page is found as the page says, and each form of the table of habits is one."""
    text, bad = (R / "README.md").read_text(), []
    if (n := len(text.split())) > PAGE:
        bad.append(f"README.md has {n} words, and {PAGE} is all it may have. What a first program doesn't need goes to a page of the guide")
    parts = re.findall(r"^```(\w*)\n(.*?)^```$", text, re.S | re.M)
    whole, said = [x for tag, x in parts if tag == "lsr"], [x for tag, x in parts if tag == "text"]
    row = re.search(r"^\| Elsewhere \| Here \|\n\| --- \| --- \|\n((?:\|.*\n)+)", text, re.M)[1]
    here = [x for line in row.strip().split("\n") for x in re.findall(r"`([^`]+)`", re.split(r"(?<!\\)\|", line)[2]) if "…" not in x and len(x) > 1]
    bad += [f"no program in this test has `{x}`, which the first page tells to write" for x in here if x not in HABITS]
    if len(whole) < 2 or len(said) != 1 or len(row.strip().split("\n")) < 20:
        bad.append("the first page has whole programs, what `check` says of a mistake, and twenty habits")
    with tempfile.TemporaryDirectory() as d:
        for i, x in enumerate([*whole, HABITS]):
            Path(d, f"whole{i}.lsr").write_text(x)
            code, out, err = laser("build", f"whole{i}.lsr", "-o", f"whole{i}.c", cwd=d)
            if code:
                bad.append(f"a program that begins with {x[:60]!r} doesn't build:\n{out}{err}")
        right, wrong = "r.items[(r.from + r.len) % 4] = x", "r.items[r.len] = x"
        Path(d, "ring.lsr").write_text(whole[0].replace(right, wrong))
        code, out, err = laser("ask", "ring.lsr", "like_a_list", "--seconds", "2", cwd=d)
        plain = lambda t: [re.sub(r"\(.* runs?, .* s\)", "", x).strip() for x in t.strip().split("\n")]
        if code != 1 or right not in whole[0] or f"`{wrong}`" not in text or not set(plain(said[0])) <= set(plain(out)):
            bad.append(f"the mistake in the ring: it ended with {code} and said\n{out}{err}and the page says\n{said[0]}")
        code, out, err = laser("help", "HashMap", cwd=d)
        if code or "Map[K, V]" not in out or err:
            bad.append(f"laser.py help HashMap ended with {code}: {out}{err}")
    return bad


if __name__ == "__main__":
    bad = questions() + first_page()
    print("\n".join(bad) or "all is as it should be")
    sys.exit(bool(bad))
