"""`check FILE`: all that is known about a file, in one line for each law and one for each function that has something open, with what to repair first.

It runs the laws and asks the prover about them and about the functions at the same time. What it says of a law is one of the four words of rule 3 in LLP 0068:

- *proved*: no input breaks it, for lists of any length. The prover shows its asserts from what the functions under it need and give, and none of those has a check that can
  fail. Or the law is given only words and arrays of a fixed size, and the prover looked at every one of them.
- *all cases up to N elements*: the prover looked at every one of those.
- *not found in N runs*: nobody knows more.
- *not looked at*: no run got to what it asserts.

Memory that runs out is not a part of any of this, and `extern` functions are taken at their word."""
import re
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from beside import Beside
from bounded import bounded, outside, whole as whole_
from clock import UNTIL, over
from generic import STD, adopt, once_each, one_of, ours, said
from laws import all_of, alone, look_at_all, source, whole
from lawful import Marks
from names import AT_ONCE, ends_with
from program import called, waits
from raw import on_word
from remember import place, read, write

HERE = Path(__file__).resolve().parent
SIZE = 4                                                    # how many elements a list has at most where the prover looks at all of them


class Runs:
    """What the runs of a law say: how many there were, if one broke it, and which blocks they got to."""

    def __init__(self, job):
        text, *hits = job.stdout.split("\1")
        self.text, self.hits, self.broken, self.died = text, {int(x) for x in hits}, job.returncode > 0, job.returncode < 0
        found = re.search(r"(?:not found in |\()(\d+) runs", text)
        self.many = int(found[1]) if found else 0
        self.all = int(found[1]) if (found := re.search(r"always \(all (\d+) cases", text)) else 0       # there are no others, so nothing is left to ask


def runs(laser, path, g, laws, folder, seconds, seed):
    """Run the laws as `ask` does, and leave the C and the program behind for the prover."""
    c, exe = Path(folder, "ask.c"), str(Path(folder, "ask"))
    c.write_text(source(g, laws))
    laser.check(g)
    laser.compile_(["-O1", "-o", exe, c, *laser.objects(path), *laser.STACK])
    return {n: Runs(job) for (n, _, _), job in zip(laws, laser.search(exe, laws, seconds, seed, True)[0])}


def small(cbmc, code, law, seconds):
    """`bounded`, and an answer that is there already isn't worked out again. Nor is that there was none after so many seconds."""
    kept = place(cbmc, law, str(SIZE), code, by=("bounded.py",))
    was = read(kept)
    if was and (was[0] != "late" or was[3] >= seconds):
        return was[:3]
    if over():
        return ("",)
    got = bounded(cbmc, code, law, SIZE, seconds)
    if got[0] in ("always", "endless") or got == ("late", got[1], ""):
        write(kept, (*got, seconds))
    return got


def number(n, what):
    return f"{n:,} {what}{'s' * (n != 1)}"


def first(told):
    """The first thing that is wrong with a function, out of all that is told about it."""
    return next((x.strip() for x in told.split("\n")[1:]), told)


def more(told):
    n = told.count("\n") - 1
    return f", and {n} more" if n > 0 else ""


def unknown(m, law):
    """What a law calls and what says too little about itself."""
    d = m.decls[law]
    mine = [m.decls[n] for n in sorted(called(d[5])) if m.decls.get(n, " ")[0] in ("fn", "pub", "extern")]
    silent = [d[2] for d in mine if not ends_with(d) and (d[0] == "extern" or not m.clear(d))]
    return f". Nothing is said of what {' and '.join(silent[:2])} {'gives' if len(silent) == 1 else 'give'}" if silent else ""


def check(laser, path, only=(), names=(), seconds=None, runs_for=1.0, seed=0, strict=False):
    """`strict` is for `stops`: whatever stays open gives a bad exit code, and not only what a run has broken."""
    if not laser.CBMC:
        raise laser.Mistakes("this takes the prover that comes with Kani: cargo install kani-verifier")
    from stands import stands
    from stops import at_the_door, in_vain, look
    start, room = time.perf_counter(), None if only or names else laser.stack(path)
    g, other = laser.program(path), laser.program(path)
    look_at_all(other)
    laser.check(other)
    adopt(g, other)                                         # copies for other types, also those that only laws ask for
    here = [d[2] for d in g.fns("law")]
    only = [m for n in only for m in [m for m in g.plan.all_called(n) if m in here] + [m for m in one_of(g, [n]) if m in g.decls and m not in here] or [n]]
    if missing := set(only) - {d[2] for d in g.fns("fn", "pub", "law")}:
        raise laser.Mistakes(f"there is no law and no function {', '.join(sorted(missing))}")
    mine = [n for n in here if not only or n in only]
    marks = Marks(g, mine)
    laws = [x for x in whole(g, mine) if x[0] in mine] if mine else []
    all_of(g)
    laser.check(g)
    fns = [n for n in only if n not in here]
    if only and mine:                                       # what a law stands on is a part of the question
        g.function
        fns += [d[2] for d in g.fns("fn", "pub") if any(g.cname(d) in reached(g, calls) for _, _, calls in laws)]
    ask = [n for n in mine if not waits(g.decls[n][5])]
    with tempfile.TemporaryDirectory() as folder, ThreadPoolExecutor(max(2, min(8, AT_ONCE[0]))) as pool:
        ran = Beside(lambda told: runs(laser, path, g, laws, folder, runs_for, seed) if laws else {})
        x = look(laser.CBMC, path, sorted({*fns, *ask}) if only else [], names, seconds or 10, room=room, laws=ask)
        ran = ran.end(until=UNTIL[0]) or {}
        m, told, calls = x.g, x.told, {n: c for n, _, c in laws}
        seen = {d[2] for d in x.fns}
        told.update({n: "nobody asked about it" for n in ask if n not in seen and n not in told})      # so nobody has shown it
        for k in sorted({k for n in ask for k in m.under(n)} - seen - told.keys()):       # a law stands on all that is under it, also on what nobody was asked to look at
            if m.decls.get(k, " ")[0] in ("fn", "pub"):
                told[k] = "nobody asked about it" + ", because of --in" * bool(names)
        shaky = {n: next((k for k in sorted(m.under(n)) if k in told), None) for n in ask}
        shown = {n for n in ask if n not in told and not shaky[n]}
        left = [n for n in ran if n not in shown and not ran[n].all and not (ran[n].broken or ran[n].died) and not outside(g, calls[n])]
        texts = {x[0]: alone(g, *x) for x in laws if x[0] in left}
        cases = dict(zip(left, pool.map(lambda n: small(laser.CBMC, texts[n], n, (seconds or 60) * (3 if whole_(g, n) else 1)), left)))      # to look at all there is takes long, and is worth it
    bad, open_ = 0, set()                                   # `open_`: what this doesn't call proved, for whatever reason
    for n in mine:
        r = ran.get(n)
        if not r:
            print(f"{n}: not known yet" if over() else f"{n}: not looked at")
            open_.add(n)
            continue
        if r.broken or r.died:
            print(said(r.text.rstrip()) or f"{n}: the program itself died")
            bad = 1
            continue
        never, how, why = marks.never(n, r.hits), "", ""
        if never:
            at, what = never
            nobody = all(m[0] is None or g.blocks.get(id(m[0])) not in r.hits for m in marks.mine[n] if m[3])
            how = "not looked at" if nobody and any(m[3] for m in marks.mine[n]) else f"not found in {number(r.many, 'run')}"
            why = f"no run got to {what + ' at ' if what else ''}{g.where(at)}"
        elif r.all and n not in shown:
            how = "always: it was given nothing, and it holds" if r.all == 1 else f"always: it holds in all {r.all:,} cases there are"
        elif n in shown:
            how = "proved"
        else:
            case = cases.get(n, ("",))
            if case[0] == "always":
                how = "proved" if whole_(g, n) else f"all cases up to {SIZE} elements, and not found in {number(r.many, 'run')}"
            else:
                how = f"not found in {number(r.many, 'run')}"
            if how != "proved":
                k = shaky[n]
                why = f"open for every length: {first(told[n])}{unknown(m, n)}" if n in told else f"open for every length, in {k}: {first(told[k])}"
        if how == "proved" and (word := sorted({c for k in m.under(n) | {n} for c in called(m.decls[k][5]) if m.decls.get(c, ' ')[0] == "extern"} | set(on_word(m, [n])))):
            how += f", if {' and '.join(word)} {'does' if len(word) == 1 else 'do'} what {'it says' if len(word) == 1 else 'they say'}"
        if how[:6] == "proved" and n in marks.nowhere and not any(x[3] for x in marks.mine[n]):
            why = f"all it says is that nothing gets to {g.where(marks.nowhere[n])}"
        print(said(f"{n}: {how}" + (f". {why[:1].upper()}{why[1:]}" if why else "")))
        if how[:6] not in ("proved", "always"):
            open_.add(n)
    hits = set().union(*(r.hits for r in ran.values())) if ran else set()
    mine_ = [d for d in x.fns if d[2] not in m.laws]
    others = not only and not names and STD not in Path(path).resolve().parents        # what is open in the library is another question
    theirs = {d[2] for d in mine_ if others and ours(m, d[1])}
    alike = {}                                              # copies for other types that have the same to say
    for d in mine_:
        if d[2] in told and d[2] not in theirs:
            alike.setdefault((d[1], first(told[d[2]]) + more(told[d[2]])), []).append(d[2])
    for (_, what), (n, *rest) in alike.items():
        body = id(g.decls[n][5])
        block = g.blocks.get(g.same_block.get(body, body))  # and all copies share the blocks of their text
        some = sum(r.many for r in ran.values() if block in r.hits)
        copies = f", and {len(rest)} other cop{'ies' if rest[1:] else 'y'}" if rest else ""
        print(said(f"{n}{copies}: {'not found in ' + number(some, 'run') if block in hits else 'not looked at'}. Open: {what}"))
    for line in once_each(m, [(d, told[d[2]]) for d in mine_ if d[2] in theirs & told.keys()], False):
        print(line)
    mine_ = [d[2] for d in mine_ if d[2] not in theirs]
    fine, needs = [n for n in mine_ if n not in told], set(x.needs) & set(mine_)
    if mine_:
        print(said(f"{len(fine)} of {number(len(mine_), 'function')} proved to fail no check{': ' + ', '.join(fine) if 0 < len(fine) <= 12 else ''}" + (f". {len(needs)} stop if there is no memory left" if needs else "")))
    at_the_door(g, [d for d in m.fns("pub") if d[2] in fine])
    in_vain(x)
    for line in stands(x, [d for d in x.fns if d[2] in mine_]):
        print(line)
    print(f"({time.perf_counter() - start:.1f} s)")
    return bad or int(strict and bool(open_ or told.keys() & {*mine_}))


def reached(g, calls):
    """Everything under these functions, by the names that C has for them."""
    out, todo = set(), list(calls)
    while todo:
        n = todo.pop()
        if n not in out:
            out.add(n)
            todo += g.made.get(n, {}).get("calls", ())
    return out
