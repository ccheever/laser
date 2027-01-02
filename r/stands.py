"""The last lines of `stops` and `check`: how much is shown of each kind of check, where the rest is, and what all of that stands on. LLP 0068.038.001.

A share is only about one kind, and there is none for the whole program: 97 % shown says nothing of the other 3. The list of open checks comes before this, and what is said here never takes its place."""
import re
from collections import Counter
from pathlib import Path
from types import SimpleNamespace

from each import facts_of
from generic import meant_in, ours, said
from names import ASSERT, COPY, CUT, EACH, FAILS, FIT, GIVES, INDEX, KEEP, KINDS, LEFT, LONG, MEMORY, NEEDS, OVER, SUM, TRY, TWO, UNEVEN, VALUE, VIEW, FACTS as SAID, facts, line_in, nodes
from program import called
from stops import DEEP, ends

WORDS = {"arithmetic": (SUM, FIT), "places in lists": (INDEX,), "pieces": (CUT,), "what a function needs": (NEEDS,), "loops that end": (LONG,)}
# These are only named if one of them is open.
MORE = {"asserts": (ASSERT,), "what a function gives": (GIVES,), "what holds when one fails": (FAILS,), "what a loop keeps": (KEEP,), "what a record says of its elements": (EACH,), "things that lie apart": (TWO,),
        "equal lengths": (COPY,), "bytes seen as something else": (VIEW,), "what a law tries": (TRY,), "where something for C begins": (UNEVEN,)}
NEVER = {VALUE, LEFT, OVER}                                 # what cannot fail in any program that builds, so it would only make the rest look better. If one does fail, that is told all the same
FACTS = {NEEDS, GIVES, FAILS, KEEP, EACH}
MOST = 5                                                    # facts, names


def counted(x, fns):
    """What `look` has found about the checks of these functions. That there is enough memory nobody can show, so it is no part of this."""
    out = SimpleNamespace(all=Counter(), open=Counter(), late=0, yet=0, where=Counter(), facts={}, unasked=[])
    for d in fns:
        if d[2] not in x.marks:
            out.unasked.append(d[2])
            continue
        checks, got = [c for c in x.marks[d[2]] if c[0] >> 24 != MEMORY], x.got.get(d[2])
        known = isinstance(got, dict) and d[2] not in x.cut
        checks = [c for c in checks if c[0] >> 24 not in NEVER or known]
        out.all.update(c[0] >> 24 for c in checks)
        among = lambda c, rows: any(int(a) == c[0] and (not b or int(b[0]) == c[1]) for a, *b in rows)
        for c in checks:
            if not isinstance(got, dict) or among(c, got["open"]):
                why = "not known yet" if d[2] in x.cut else "no answer in time" if not isinstance(got, dict) or among(c, got.get("late", ())) else ""
                out.open[c[0] >> 24] += 1
                out.late += why[:3] == "no "
                out.yet += why[:3] == "not"
                out.where[d[2]] += 1
                if c[0] >> 24 in FACTS:                     # what somebody needs, or what a record says, stands elsewhere
                    at = (c[1] or c[0]) & 0xffffff
                    out.facts[at] = out.facts.get(at, why) and why
    return out


def few(names, most=MOST):
    """As in a sentence."""
    names = [*names[:most], f"{len(names) - most} more"] if len(names) > most else list(names)
    return " and ".join([", ".join(names[:-1]), names[-1]] if names[1:] else names)


def share(name, shown, all_):
    """In percent only if there are many, and never 100 if one is open."""
    return f"{name} {shown} of {all_}" + (f" ({min(99, round(100 * shown / all_))} %)" if shown < all_ and all_ >= 100 else "")


def fact(g, at):
    """A fact as it stands in the program, and whose it is."""
    d = max((d for d in g.decls.values() if d[0] != "file" and isinstance(d[1], int) and d[1] <= at and d[1] >> 16 == at >> 16), key=lambda d: d[1])
    line = g.texts[at >> 16].split("\n")[line_in(g, at) - 1].split("//")[0].strip()
    return f"{g.where(at)} {said(d[2]).split('[')[0]} {line[:100]}{'…' * (len(line) > 100)}"


def with_facts(g, todo):
    """The records that say something of their elements, in these types and in what they hold."""
    out, seen, todo = [], set(), list(todo)
    while todo:
        t = todo.pop(0)
        if not isinstance(t, tuple) or t in seen:
            continue
        seen.add(t)
        out += [t] if t[0] == "struct" and facts_of(g, t) else []
        todo += [t[1]] if t[0] in ("array", "loan", "list", "or") else [x for _, x in g.fields(t)] if t[0] == "struct" else [x for _, fs in g.cases(t) for _, x in fs] if t[0] == "enum" else []
    return out


def from_c(g, fns):
    """Those that C hands to these functions, each with how much it says."""
    return {said(t[1]): len(g.decls[t[1]][4]) for t in with_facts(g, [t for d in fns if d[0] == "pub" for _, _, t in g.params(d)])}


def only_asked(g, bodies):
    """The functions that a fact in these asks, however far. A question takes it that they came back. A program that ships doesn't call them for that, so nothing stops there."""
    names = {n for x in bodies for s in nodes(x) if s[0] in SAID for w in meant_in(g, called(s[2])) for n in g.reach(w, True)}
    return {d[2] for d in g.fns("fn", "pub") if d[2] in names or g.copies.get(d[2], ("",))[0] in names}


def on_whom(x, fns):
    """Whose word is taken, of those that weren't asked: what somebody gives, what holds when he fails, and what he leaves in a record. A question sees through some functions. It believes the facts in there, too,
    such as what one hands to somebody who needs something, and it takes the word of those behind them. Of what only a fact asks it believes every check."""
    g, asked, seen, todo, others, inside, types = x.g, {d[2] for d in fns if d[2] in x.marks}, set(), [d[2] for d in fns], set(), set(), []      # nor of those about whom nobody could ask
    while todo:
        n = todo.pop()
        if n in seen:
            continue
        seen.add(n)
        types += [t for _, _, t in g.params(g.decls[n])]
        for m, through in g.proof_edges.get(n, {}).items():
            if through or g.decls[m][0] != "extern" and g.fold(g.decls[m]):      # of a sum over a list (folds.py) it looks into the last turn, which has kept its facts if the call came back
                todo.append(m)
                inside.add(m)
            if not through:
                others.add(m)
                types += [t for mode, _, t in g.params(g.decls[m]) if mode != "read"] + [g.function(g.decls[m])["gives"]]
    has = lambda kind: [m for m in others - asked if facts(g.decls[m][5], kind)]
    text = lambda g, n: g.function(g.decls[n])["text"]
    kinds = lambda n: {int(c) >> 24 for c in re.findall(r"\bAT\((\d+)\)", text(g, n))} - {0, MEMORY, *NEVER}
    plain, records = g.plain, {f"{g.plain.prefix}{g.plain.c(t)}": said(t[1]) for t in with_facts(g, types)}
    only = [n for n in only_asked(g, [g.decls[n][5] for n in seen] + [facts(g.decls[n][5], k) for n in others for k in ("needs", "gives", "fails")]) - asked if kinds(n)]
    inside = [n for n in inside - asked if FACTS & kinds(n) and n not in only]                  # what those check has the facts in it
    left = {d[2]: {records[n] for n in re.findall(r"\beach\d+_(\w+)\(", text(plain, d[2])) if n in records} for d in x.every if d[2] not in {*asked, *inside}} if records else {}
    left = {n: them for n, them in left.items() if them}
    who = lambda names, one, more: f"{few(sorted(map(said, names)), 4)} {more if names[1:] else one}"
    return [f"what {who(names, 'gives', 'give')}" for names in [has("gives")] if names] + [f"what holds when {who(names, 'fails', 'fail')}" for names in [has("fails")] if names] + \
        [f"what {who([*left], 'leaves', 'leave')} in {few(sorted(set().union(*left.values())))}"] * bool(left) + \
        [f"the facts in {who(inside, '', '')}".rstrip()] * bool(inside) + [f"what {who(only, 'checks', 'check')}"] * bool(only)


def for_nobody(x):
    """The functions for any type that nobody uses, but those of the library: they have no copy, so there is nothing to ask about."""
    g = x.g
    used = {base for base, _ in g.copies.values()}
    return [] if x.only else [n for n, d in g.decls.items() if d[0] == "anyfn" and n not in used and not ours(g, d[1]) and (not x.names or Path(g.files[d[1] >> 16]).stem in x.names)]


def stands(x, fns):
    """These lines, for functions about which `look` has found out what it could."""
    g, n, many = x.g, counted(x, fns), len(fns)
    named = {w: ks for w, ks in {**WORDS, **MORE, **{KINDS[k]: (k,) for k in n.open if not any(k in ks for ks in [*WORDS.values(), *MORE.values()])}}.items()
             if sum(n.all[k] for k in ks) and (w in WORDS or any(n.open[k] for k in ks))}
    rest = sum(v for k, v in n.all.items() if k not in NEVER and not any(k in ks for ks in named.values()))
    others = ("the only check" if rest == 1 else f"all {rest} checks") if not named else "and one other" if rest == 1 else f"and all {rest} others"
    if named or rest:
        yield "Shown: " + ", ".join([share(w, sum(n.all[k] - n.open[k] for k in ks), sum(n.all[k] for k in ks)) for w, ks in named.items()] + [others] * bool(rest))
    open_, most = sum(n.open.values()), n.where.most_common(3)
    if open_ and many > 1:
        where = few([said(k) for k in n.where]) if len(n.where) <= 3 else f"the most in {few([f'{said(k)} ({v})' for k, v in most])}"
        some = lambda k: "All of that" if k == open_ else f"{k} of the {open_}"
        yield (f"Open: {open_} check{'s' * (open_ > 1)} in {len(n.where)} of {many} functions, {where}" + f". {some(n.late)} only because there was no answer in time" * bool(n.late) +
               f". {some(n.yet)} {'is' if n.yet in (1, open_) else 'are'} not known yet. The same command goes on from there, and if it gets no further, it needs more seconds" * bool(n.yet))
    if n.unasked:
        yield f"Nobody could ask about {len(n.unasked)} of {many} functions, so their checks are in no share: {few([said(k) for k in n.unasked])}"
    if idle := for_nobody(x):
        yield f"Nobody here uses {few([*map(said, idle)])}, so nothing is known about {'them' if idle[1:] else 'it'}: what is for any type is only looked at for the types that somebody uses it with"
    if n.facts:                                             # @ref LLP 0068.038.001#what-changes — a check is only shown if the facts that it counts on hold
        rows = [fact(g, at) + f" ({why})" * bool(why) for at, why in sorted(n.facts.items())]
        yield f"This holds only if {'these facts do, and they are open themselves' if rows[1:] else 'this fact does, and it is open itself'}: " + "; ".join(rows[:MOST] + [f"and {len(rows) - MOST} more"] * (len(rows) > MOST))
    if others := on_whom(x, fns):
        yield f"This stands on {few(others)}, and that wasn't asked about now"
    if theirs := from_c(g, fns):
        them, sum_ = "them" if theirs.keys() - [*theirs][:1] else "it", sum(theirs.values())
        yield f"C has to hand back {few([*theirs])} as this program left {them}, and may not use {them} again after a stop: {sum_} fact{'s' * (sum_ > 1)} {'are' if sum_ > 1 else 'is'} about {them}"
    if x.stack or x.room and not x.found:
        yield "Stack: " + (". ".join(depth(x)) or "not known yet")


def depth(x):
    """How much stack these functions take, and through whom nobody can know that."""
    g, got = x.g, x.got
    endless = [d for d in x.every if g.circle(d[2]) and not ends(g, d[2], got) and (not isinstance(got.get(d[2]), dict) or got[d[2]]["again"])]      # also if nobody has an answer about it
    who = {d[2] for d in endless}
    reach = sorted(n for n in x.stack if who & (g.under(n) | {n}))              # whoever leads to one that may call itself for ever
    if reach:
        rings, all_ = {}, set().union(*(g.under(n) | {n} for n in reach))
        again = lambda d: got[d[2]]["again"] if isinstance(got.get(d[2]), dict) else []
        for d in sorted((d for d in endless if d[2] in all_), key=lambda d: not again(d)):         # one for each ring, and if somebody knows it, the call that goes round
            rings.setdefault(frozenset(g.circle(d[2])), f"{said(d[2])} at {g.where(int(again(d)[0][0]) & 0xffffff if again(d) else d[1])}")
        yield f"{few([said(n) for n in reach])} may go deeper than {DEEP} calls, through {few([*rings.values()], 3)}"
    rest = {n: b for n, b in x.stack.items() if n not in reach}
    if rest:
        under = {k for n in rest for k in g.under(n) | {n}}
        others = sorted({said(n) for n in under | set().union(*(called(g.decls[k][5]) for k in under if k in g.decls)) if n in g.raw or g.decls.get(n, " ")[0] == "extern"})
        yield (f"{'All others take at' if reach else 'at'} most {-(-max(rest.values()) // 1024)} KB" +
               (f" beside what {few(others)} {'takes' if len(others) == 1 else 'take'}, which nobody has counted" if others else ""))
