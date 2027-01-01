"""Programs from found.txt, that others found and that are right now: python3 -B tests/found.py [WORD…]. Each says what is done with it and what has to come out.

`$ …` is a command, with `laser` for laser.py. `= …` has to be in what the one before it says, `! …` must not be, and `=> 2` behind a command is how it ends (0 if nothing is
there). `==== NAME` begins a file."""
import os, re, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent


def one(text):
    title, _, rest = text.partition("\n")
    head, *files = re.split(r"^==== ", rest, flags=re.M)
    bad, out = "", ""
    with tempfile.TemporaryDirectory() as d:
        for f in files:
            name, _, x = f.partition("\n")
            Path(d, name).write_text(x)
        for line in head.splitlines():
            kind, what = line[:1], line[2:]
            if kind == "$":
                what, want = re.fullmatch(r"(.*?)(?: => (\d+))?", what).groups()
                try:
                    done = sp.run(re.sub(r"\blaser\b", lambda m: f"'{sys.executable}' -B '{HERE.parent / 'laser.py'}'", what), shell=True, cwd=d, capture_output=True, text=True, timeout=100, env={**os.environ, "LASER_HANDS": "4"})
                except sp.TimeoutExpired:
                    return f"{title}: `{what}` doesn't end\n"
                out = done.stdout + done.stderr
                if done.returncode != int(want or 0) or "Traceback" in out:
                    bad += f"{title}: `{what}` ended with {done.returncode}: {out[-1200:]}\n"
            elif kind and "=!".find(kind) >= 0 and bool(re.search(what, out)) != (kind == "="):
                bad += f"{title}: {'not said' if kind == '=' else 'said'}: {what}\n{out[-1200:]}\n"
    return bad


def main():
    texts = [x for x in re.split(r"^-------- ", (HERE / "found.txt").read_text(), flags=re.M)[1:] if not sys.argv[1:] or any(w in x.split("\n")[0] for w in sys.argv[1:])]
    with ThreadPoolExecutor(6) as pool:
        bad = "".join(pool.map(one, texts))
    print(bad or f"{len(texts)} programs do what they should")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
