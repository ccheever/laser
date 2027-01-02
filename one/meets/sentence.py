"""Does one sentence in a task bring laws that stop wrong merges? Ten changes out of `blind.jsonl`, each made again by two fresh agents. One of the two was told that the change has to come with a law.

    python3 -B one/meets/sentence.py [NAME ...] [--repaired | --others] [--compiler FOLDER]

`sentence.jsonl` has for each agent its change as a patch (`patch`) and what it cost. Without another word this asks if the change is right, and what its laws say once it has met the other side of its pair.
Where git finds a conflict there, `both` takes both changes as they are, and adapts neither to the other. With `--repaired` the same merge is repaired first (`repair`): a law that breaks there as well counts on something that the other side changed on purpose.
With `--others` each change meets all others in `blind.jsonl` that start from the same program. A merge counts as wrong if one of the two laws breaks that the authors of `blind.jsonl` kept to themselves."""
import argparse, json, os, re, shutil, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from blind import HERE, TOP, built
from laws import PAIRS, apply, ask, merged, rows

OTHER = {"ours": "theirs", "theirs": "ours"}


def laws_in(folder):
    """The text of each law, without comments."""
    out = {}
    for f in folder.glob("*.lsr"):
        for block in re.split(r"^(?=\S)", f.read_text(), flags=re.M):
            if m := re.match(r"law (\w+)", block):
                out[m[1]] = re.sub(r"\s*//.*", "", block).strip()
    return out


def one(todo, laser):
    """A change `x` that meets a side of a pair, or nobody. Gives what came out, and which laws broke: the hidden ones, those of this change, and older ones."""
    x, other, repaired = todo
    p = PAIRS[x["pair"]]
    with tempfile.TemporaryDirectory() as tmp:
        def folders(n):
            at = Path(tmp) / n.replace("/", "-")
            if not at.exists():
                at.mkdir()
                built(PAIRS[n], at)
            return at
        at = folders(x["pair"])
        mine, to = Path(tmp) / "mine", Path(tmp) / "met"
        shutil.copytree(at / "base", mine)
        apply(x["patch"], mine)
        hidden = [(p, x["side"])]
        if not other:
            shutil.copytree(mine, to)
        else:
            hidden.append((PAIRS[other[0]], other[1]))
            bad = merged(mine, at / "base", folders(other[0]) / other[1], to)
            if bad and other[0] != x["pair"]:
                return todo, "conflict", [], [], []
            if bad:
                shutil.rmtree(to)
                shutil.copytree(mine, to)
                apply(x["both"], to)
            if repaired:
                apply(x["repair"], to)
        was, now = laws_in(at / "base"), laws_in(mine)
        with open(to / p["main"], "a") as f:
            for q, side in hidden:
                f.write("\n" + re.sub(r"^law ", "law hidden_", q["law_" + side].strip(), flags=re.M) + "\n")
        code, broken = ask(laser, to / p["main"])
        kept = [b for b in broken if b.startswith("hidden_")]
        own = [b for b in broken if b in now and now[b] != was.get(b)]
        return todo, "doesn't compile" if code == 2 else "wrong" if kept else "right", kept, own, [b for b in broken if b not in kept + own]


if __name__ == "__main__":
    o = argparse.ArgumentParser()
    o.add_argument("name", nargs="*")
    o.add_argument("--repaired", action="store_true")
    o.add_argument("--others", action="store_true")
    o.add_argument("--compiler", type=Path, default=TOP / "r", help="the folder of another compiler")
    o = o.parse_args()
    os.environ.setdefault("LASER_CACHE", tempfile.mkdtemp())
    todo = []
    for x in rows("sentence.jsonl"):
        p, me = PAIRS[x["pair"]], (x["pair"], x["side"])
        if o.name and not any(x["pair"].startswith(n) for n in o.name):
            continue
        if o.others:
            same = [q["name"] for q in PAIRS.values() if (q["from"], q["main"], q.get("first")) == (p["from"], p["main"], p.get("first")) and q["name"] != x["pair"]]
            todo += [(x, (n, side), False) for n in same for side in ("ours", "theirs")]
        else:
            todo += ([] if o.repaired else [(x, None, False)]) + [(x, (x["pair"], OTHER[x["side"]]), o.repaired)] * (not o.repaired or "repair" in x)
    told = {}
    with ThreadPoolExecutor(3) as pool:
        for (x, other, _), how, kept, own, old in pool.map(lambda t: one(t, o.compiler / "laser.py"), todo):
            if other:
                how += ", stopped by a law of this change" if own else ", stopped by an older law" if old else ""
            if not o.others or kept or own or old or how == "doesn't compile":
                print(f"{x['pair']} {x['side']}, {'with the sentence' if x['sentence'] else 'without it'}, {'and ' + ' '.join(other) if other else 'alone'}: {how}. {', '.join(kept + own + old)}".rstrip(), flush=True)
            k = ("with the sentence" if x["sentence"] else "without it", "met" if other else "alone")
            told.setdefault(k, []).append(how)
    for k, hows in sorted(told.items()):
        print(f"{k[0]}, {k[1]}: {len(hows)}. " + ", ".join(f"{h}: {hows.count(h)}" for h in sorted({*hows})))
