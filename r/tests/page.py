"""What stands on the first page of the guide is so: its programs build, `check` says what it says there, and each form in its table of habits is one. LLP 0068.040.000."""
import re, subprocess as sp, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
TOOL, PAGE = HERE.parent / "laser.py", HERE.parent / "README.md"
MOST = 3813                                                 # so many words it may have. What a first program doesn't need goes to a page of the guide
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
fn same_bits(d: u16) -> i16: return d as i16
law the_bits(): assert same_bits(0xfffe) == -2 and same_bits(7) == 7
"""


def laser(*args, cwd=HERE):
    done = sp.run([sys.executable, "-B", TOOL, *args], cwd=cwd, capture_output=True, text=True, stdin=sp.DEVNULL)
    return done.returncode, done.stdout, done.stderr


def first_page():
    """All that is a whole program builds, the mistake on the page is found as the page says, and each form of the table of habits is one."""
    text, bad = PAGE.read_text(), []
    if (n := len(text.split())) > MOST:
        bad.append(f"README.md has {n} words, and {MOST} is all it may have. What a first program doesn't need goes to a page of the guide")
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
        code, out, err = laser("ask", f"whole{len(whole)}.lsr", "the_bits", cwd=d)
        if code or "the_bits: " not in out:
            bad.append(f"the forms give something else than the page says: it ended with {code} and said\n{out}{err}")
        right, wrong = "r.items[(r.from + r.len) % 4] = x", "r.items[r.len] = x"
        Path(d, "ring.lsr").write_text(whole[0].replace(right, wrong))
        code, out, err = laser("ask", "ring.lsr", "like_a_list", "--seconds", "2", cwd=d)
        plain = lambda t: [re.sub(r"\(.* runs?, .* s\)", "", x).strip() for x in t.strip().split("\n")]
        if code != 1 or right not in whole[0] or f"`{wrong}`" not in text or not set(plain(said[0])) <= set(plain(out)):
            bad.append(f"the mistake in the ring: it ended with {code} and said\n{out}{err}and the page says\n{said[0]}")
    return bad


if __name__ == "__main__":
    bad = first_page()
    print("\n".join(bad) or "all is as it should be")
    sys.exit(bool(bad))
