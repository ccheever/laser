"""Would a law with each change stop the wrong merges? 28 changes out of `blind.jsonl`, with laws by agents who knew only that one side.

    python3 -B one/meets/laws.py [NAME ...] [--repaired | --others] [--compiler FOLDER]

`laws.jsonl` has for each change what its agent added to the program, and for four of the pairs a repair of git's merge (`repair`). For the other six crossings the repairs are those of `landings.jsonl`.
Without another word the laws of both sides go into git's merge: does one break? With `--repaired` they go into the repaired merge: a law that breaks there as well counts on something that the other side changed on purpose.
With `--others` the 28 changes meet in all other pairs that start from the same program and that git merges without a conflict. Nobody has made these to be right or wrong together."""
import argparse, itertools, json, os, re, shutil, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from blind import HERE, TOP, built

rows = lambda name: [json.loads(x) for x in (HERE / name).read_text().splitlines()]
PAIRS, LAWS = {p["name"]: p for p in rows("blind.jsonl")}, {(x["pair"], x["side"]): x for x in rows("laws.jsonl")}


def apply(patch, at):
    if patch.strip():
        sp.run(["git", "apply", "--whitespace=nowarn", "-"], cwd=at, input=patch, text=True, check=True)


def merged(ours, base, theirs, to):
    """Git's merge of two folders. Gives the names of the files with a conflict."""
    to.mkdir()
    bad = []
    for f in sorted({x.name for s in (ours, theirs) for x in s.iterdir()}):
        if all((s / f).exists() for s in (ours, base, theirs)):
            got = sp.run(["git", "merge-file", "-p", *(str(s / f) for s in (ours, base, theirs))], capture_output=True)
            bad += [f] * (got.returncode != 0)
            (to / f).write_bytes(got.stdout)
        else:
            shutil.copy(next(s / f for s in (ours, theirs) if (s / f).exists()), to)
    return bad


def with_laws(to, side, patch):
    """What somebody added to one side goes into the merged program, as git would do it. Where both stand at one place, both stay, each as a whole."""
    new = Path(tempfile.mkdtemp(dir=to.parent)) / "new"
    shutil.copytree(side, new)
    apply(patch, new)
    for f in sorted(x.name for x in new.iterdir()):
        if not (side / f).exists():
            shutil.copy(new / f, to)
        elif (side / f).read_bytes() != (new / f).read_bytes():
            text = sp.run(["git", "merge-file", "-p", "--diff3", "-L", "A", "-L", "B", "-L", "C", *(str(s / f) for s in (to, side, new))], capture_output=True, text=True).stdout
            text = re.sub(r"<<<<<<< A\n(.*?)\|\|\|\|\|\|\| B\n\s*=======\n(.*?)>>>>>>> C\n", r"\1\n\2", text, flags=re.S)
            assert "<<<<<<< A" not in text, (f, "both changed the same lines")
            (to / f).write_text(text)


def ask(laser, file):
    """0 if all laws hold, 1 if one breaks, 2 if it doesn't compile. And the names of those that break."""
    got = sp.run([sys.executable, "-B", str(laser), "ask", str(file), "--seconds", "3"], capture_output=True, text=True)
    return got.returncode, [x.split(":")[0] for x in got.stdout.split("\n") if re.match(r"\w+: ", x) and ": not found in" not in x and ": always" not in x]


def one(todo, laser):
    """Two changes, each (pair, side), and a repair or none."""
    (a, b), repair = todo
    with tempfile.TemporaryDirectory() as tmp:
        at = {}
        for n in {a[0], b[0]}:
            at[n] = Path(tmp) / n.replace("/", "-")
            at[n].mkdir()
            built(PAIRS[n], at[n])
        to = Path(tmp) / "merged"
        if bad := merged(at[a[0]] / a[1], at[a[0]] / "base", at[b[0]] / b[1], to):
            return todo, None, bad
        apply(repair, to)
        for n, side in (a, b):
            with_laws(to, at[n] / side, LAWS[n, side]["added"])
        return todo, *ask(laser, to / PAIRS[a[0]]["main"])


if __name__ == "__main__":
    o = argparse.ArgumentParser()
    o.add_argument("name", nargs="*")
    o.add_argument("--repaired", action="store_true")
    o.add_argument("--others", action="store_true")
    o.add_argument("--compiler", type=Path, default=TOP / "r", help="the folder of another compiler")
    o = o.parse_args()
    os.environ.setdefault("LASER_CACHE", tempfile.mkdtemp())
    names = sorted({n for n, _ in LAWS})
    if o.others:
        program = lambda c: (PAIRS[c[0]]["from"], PAIRS[c[0]]["main"])
        todo = [((a, b), "") for a, b in itertools.combinations(sorted(LAWS), 2) if a[0] != b[0] and program(a) == program(b)]
    else:
        both = lambda n: ((n, "ours"), (n, "theirs"))
        landed = {x["pair"]: x["beyond git's merge"] for x in rows("landings.jsonl")}
        repairs = {**landed, **{n: x["repair"] for (n, _), x in LAWS.items() if "repair" in x}}
        todo = [(both(n), repairs[n] if o.repaired else "") for n in names if not o.repaired or PAIRS[n]["kind"] == "crossing"]
    todo = [x for x in todo if not o.name or any(c[0].startswith(n) for c in x[0] for n in o.name)]
    told = []
    with ThreadPoolExecutor(3) as pool:
        for ((a, b), _), code, what in pool.map(lambda x: one(x, o.compiler / "laser.py"), todo):
            how = "git finds a conflict" if code is None else ["all laws hold", "broken: " + ", ".join(what), "it doesn't compile"][code]
            kind = "other" if o.others else PAIRS[a[0]]["kind"]
            told.append((kind, how.split(":")[0]))
            print(f"{a[0] if a[0] == b[0] else f'{a[0]} {a[1]} and {b[0]} {b[1]}'} ({kind}): {how}", flush=True)
    for kind in dict.fromkeys(k for k, _ in told):
        mine = [h for k, h in told if k == kind]
        print(f"{kind}: {len(mine)}. " + ", ".join(f"{h} {mine.count(h)}" for h in dict.fromkeys(mine)))
