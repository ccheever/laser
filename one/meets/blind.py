"""48 pairs of changes by three agents who knew nothing of the merge check: 24 that are wrong together and 24 harmless ones. What notices which?

    python3 -B one/meets/blind.py [NAME ...] [--compiler FOLDER] [--hidden]      # names as in `a/07`, without any all of them

Git merges all 48 without a conflict. `blind.jsonl` has for each the program it starts from, both changes with the words of their author, two laws that the author kept out of the program, and for a crossing what is wrong and in which function to look.
What is asked: does the merged program compile, and do its own laws hold (`laws`)? What does `check` name with both sides as `--old`? With `--hidden` the two laws are put in, so that each crossing breaks and no harmless pair does.

The counts in LLP 0068.042.004 are those of the first run on them, with the compiler of `029021468b`. Whoever has read the pairs, as I have since, can't count on them again: a change of the check needs new ones."""
import argparse, json, os, re, shutil, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
TOP = HERE.parents[1]


def built(p, to):
    """Both sides and what git makes of them."""
    files = [x.name for x in (TOP / p["from"]).glob("*.lsr") if x.name == p["main"] or len(x.name) != 6]      # s1.lsr to s4.lsr are programs of their own
    for side, patches in ("base", []), ("ours", [p["patch_ours"]]), ("theirs", [p["patch_theirs"]]):
        at = to / side
        at.mkdir()
        for f in files:
            shutil.copy(TOP / p["from"] / f, at)
        for x in [p[k] for k in ("first",) if k in p] + patches:
            sp.run(["git", "apply", "--whitespace=nowarn", "-"], cwd=at, input=x, text=True, check=True)
    (to / "merged").mkdir()
    for f in sorted({x.name for s in ("ours", "theirs") for x in (to / s).iterdir()}):
        if f not in files:                                  # one side brings it along
            shutil.copy(next(x for s in ("ours", "theirs") if (x := to / s / f).exists()), to / "merged")
            continue
        got = sp.run(["git", "merge-file", "-p", *(str(to / s / f) for s in ("ours", "base", "theirs"))], capture_output=True)
        assert got.returncode == 0, (p["name"], f, "a conflict")
        (to / "merged" / f).write_bytes(got.stdout)
    return {s: to / s / p["main"] for s in ("ours", "theirs", "merged")}


def named(text, head):
    """The functions in one of the lists that `check` prints."""
    block = (m := re.search(rf"^{head}.*\n((?:  \S.*\n)*)", text, re.M)) and m[1] or ""
    return [x.split()[-1].split(".")[-1] for row in re.findall(r"^  (\S.*?)(?: \(a law\))?: ", block, re.M) for x in row.replace(" and ", ", ").split(", ") if ":" in x or head != "Read "]


def one(p, laser, hidden):
    def run(*a):
        got = sp.run([sys.executable, "-B", str(laser), *map(str, a)], capture_output=True, text=True)
        return got.returncode, got.stdout
    with tempfile.TemporaryDirectory() as tmp:
        at = built(p, Path(tmp))
        if hidden:
            with open(at["merged"], "a") as f:
                f.write(f"\n{p['law_ours'].strip()}\n\n{p['law_theirs'].strip()}\n")
            return p, run("ask", at["merged"], "--seconds", 2)[0], None, None
        laws = run("ask", at["merged"])[0]
        code, said = run("check", at["merged"], "--old", at["ours"], "--old", at["theirs"])
    return p, laws, code, said


if __name__ == "__main__":
    a = argparse.ArgumentParser()
    a.add_argument("name", nargs="*")
    a.add_argument("--compiler", type=Path, default=TOP / "r", help="the folder of another compiler")
    a.add_argument("--hidden", action="store_true")
    a = a.parse_args()
    os.environ.setdefault("LASER_CACHE", tempfile.mkdtemp())
    pairs = [p for p in map(json.loads, (HERE / "blind.jsonl").read_text().splitlines()) if not a.name or any(p["name"].startswith(n) for n in a.name)]
    rows = []
    with ThreadPoolExecutor(3) as pool:
        for p, laws, code, said in pool.map(lambda p: one(p, a.compiler / "laser.py", a.hidden), pairs):
            how = ["its laws hold", "one of its laws breaks", "it doesn't compile"][laws]
            if a.hidden:
                print(f"{p['name']} {p['kind']}: with both hidden laws, {how}", flush=True)
                continue
            read, n = named(said, "Read "), int((m := re.search(r"^Asked again: ([\d,]+)", said, re.M)) and m[1].replace(",", "") or 0)
            right = {*p["look_at"]} & {*read}
            rows.append((p["kind"], laws, bool(read), bool(right), n, "Open now" in said))
            print(f"{p['name']} {p['kind']}: {how}. To read: {', '.join(read) or 'nothing'}{f' (right: {chr(44).join(sorted(right))})' if right else ''}. Asked again: {n}", flush=True)
    for kind in ("crossing", "harmless") if rows else ():
        mine = [r for r in rows if r[0] == kind]
        quiet = [r for r in mine if not r[1]]
        print(f"{kind}: {len(mine)}, and git and today's check let {len(quiet)} through. Of these: something to read {sum(r[2] for r in quiet)}, the right function {sum(r[3] for r in quiet)}, something open only now {sum(r[5] for r in quiet)}, nothing to read and nothing asked again {sum(not r[2] and not r[4] for r in quiet)}")
