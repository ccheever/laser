"""Promises about the machine code that ships: python3 -B tests/ships.py [WORD ...]. ships.txt has programs whose promises are true and others where they are false, and what is said then.
Behind `---- C` stands the C beside a program, and `for x86_64-linux:` in its first line is another machine, or `for node:`."""
import os, platform, re, subprocess as sp, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
TOOL = HERE.parent / "laser.py"


def build(d, text, out="a.dylib", *more, env={}):
    text, _, c = text.partition("---- C\n")
    Path(d, "a.lsrr").write_text(text)
    Path(d, "a.c").write_text(c) if c else Path(d, "a.c").unlink(missing_ok=True)
    Path(d, out).unlink(missing_ok=True)                    # what was there before a build that is refused stays there
    done = sp.run([sys.executable, "-B", TOOL, "build", "a.lsrr", "-o", out, *more], cwd=d, capture_output=True, text=True, env={**os.environ, **env})
    return done.returncode, done.stdout + done.stderr, Path(d, out).exists()


def main():
    bad = many = 0
    with tempfile.TemporaryDirectory() as d:
        guide = re.search(r"## What ships.*?```lsrr\n(.*?)```", (HERE.parent / "guide/machine.md").read_text(), re.S)[1]
        for ask in [*(HERE / "ships.txt").read_text().split("-------- ")[1:], "yes the guide\n" + guide]:
            head, text = ask.split("\n", 1)
            if sys.argv[1:] and not any(w in head for w in sys.argv[1:]):
                continue
            many += 1
            machine = re.match(r"\w+ later for (\w+-?\w+): ", head)
            how = [] if not machine else ["a.node", "--js"] if machine[1] == "node" else ["a.wasm" if machine[1] == "wasm32" else "a.so", "--target", machine[1]]
            code, said, there = build(d, text, *(how or ["a.dylib"]), *["--cores"] * (" at once" in text and head[4:15] != "on one core"))
            want = head.rpartition(": ")[2]
            if (code, "" if "`at once` runs on one core" in said and said.count("\n") == 1 else said, there) != (0, "", True) if head[:4] == "yes " else (code, there) != (2, False) or want not in said:
                bad += 1
                print(f"{head}\n  {'it built' if not code else f'ended with {code}'}: {said}")
    print(f"{many - bad} of {many} are as they should be")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
