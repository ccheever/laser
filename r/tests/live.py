"""Which names for a place in a list live on after a call: python3 -B tests/live.py [WORD ...]. live.txt has the programs, and says what each is for."""
import os, re, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
HEAD = """record Obj:
	kind: u32
	subs: u32[+]

record Small:
	objs: Obj[+]

record State:
	n: u32
	objs: Obj[+]
	seen: u32[+]
	other: Small

"""
STEP = """
pub fn step(edit a: State, o: u32) -> u32:
	if o >= a.objs.len: return 0
	read ob = a.objs[o]
	act(edit a, o)
	return ob.kind                              // here
"""
ACT = re.compile(r"^((?:inline )?fn act\(.*\):)\n(?:\t.*\n|\n(?=\t))+", re.M)


def programs():
    for part, end in zip((HERE / "live.txt").read_text().split("========\n"), (STEP, "")):
        for x in part.split("-------- ")[1:]:
            title, body = x.split("\n", 1)
            use = "use map\n\n" * ("use map\n" in body)
            yield title, use + HEAD + body[len(use):].rstrip("\n") + "\n" + end


def told(d, text, *more, stops=False):
    """What is wrong with this program, or nothing. A law is there only for `check`, and `stops` always says something."""
    Path(d, "a.lsrr").write_text(text)
    word = ["stops", "a.lsrr"] if stops else ["check", "a.lsrr"] if "\nlaw " in text else ["build", "a.lsrr", "-o", "a.o", *more]
    done = sp.run([sys.executable, "-B", HERE.parent / "laser.py", *word], cwd=d, capture_output=True, text=True, stdin=sp.DEVNULL, env={**os.environ, "LASER_CACHE": d + "/kept"})
    return (done.stdout + done.stderr).strip() or f"it ended with {done.returncode}" if stops or done.returncode else ""


def one(program):
    title, text = program
    line = next((i for i, x in enumerate(text.split("\n"), 1) if x.endswith("// here")), 0)
    want = "" if title[:3] == "on:" else re.escape(title.split(": ")[-1]) if title[:3] in ("no:", "sto") else rf"a\.lsrr:{line}: \w+ is over"
    good = lambda said: bool(re.search(want, said)) if want else not said
    bad = []
    for more in ((), ("--parts",))[:1 if title[:5] == "stops" else 2]:
        with tempfile.TemporaryDirectory() as d:
            said = told(d, text, *more, stops=title[:5] == "stops")
        bad += [] if good(said) else [f"{title} ({'in parts' if more else 'whole'})\n  said: {said[:300]}"]
    if (act := ACT.search(text)) and title[:3] != "no:" and "(always)" not in title and "fast act" not in text and title[:5] != "stops":
        with tempfile.TemporaryDirectory() as d:
            tame = text[:act.start()] + act[1] + "\n\treturn\n" + text[act.end():]
            for x, fine in ((tame, lambda said: not said), (text, good), (tame, lambda said: not said)):
                said = told(d, x, "--parts")
                bad += [] if fine(said) else [f"{title} ({'before the change' if x is tame else 'after the change'})\n  said: {said[:300]}"]
    return "\n".join(bad)


def main():
    jobs = [x for x in programs() if not sys.argv[1:] or any(w in x[0] for w in sys.argv[1:])]
    with ThreadPoolExecutor(8) as pool:
        got = list(pool.map(one, jobs))
    print("\n".join([*filter(None, got), f"{got.count('')} of {len(got)} are as they should be"]))
    return got.count("") != len(got)


if __name__ == "__main__":
    sys.exit(main())
