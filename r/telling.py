"""What `stops` says of a check that it can't close, and of what stands before a function: see stops.py."""
import re

from adds import shown
from generic import plainly, said
from names import FIT, KINDS, LONG, PLACES, TWO, nodes
from program import BITS, loan


def open_check(d, code):
    """What may happen at this check of the function `d`, and what helps where that is hard to guess."""
    kind, at = code >> 24, code & 0xffffff
    if kind == LONG:
        return "may go on for ever: nothing in it is seen to go up in every turn, or down in every turn"
    if kind == TWO:
        for x in nodes(d[5]):
            if x[0] == "call" and x[1] == at and (met := one_root(x[3])):
                return f"{KINDS[kind]}: {' and '.join(map(piece_of, met))}, which {said(x[2][-1])} is given. `let ok = {x[2][-1]}(…) else: …` says what happens then"
    made = {x[2][2] for x in nodes(d[5]) if x[0] == "call" and x[1] == at and x[2][0] == "name" and x[2][2] in (*BITS, "f64", "f32")}
    return kind == FIT and no_float(made) or KINDS[kind]


def no_float(made):
    """`f64(n)` is exact, or it stops, and nobody thinks of that where the numbers of a test are small. `made`: the types that something in this line is made into."""
    return f"no {min(made)} is equal to this number: `rounded(…)` takes the nearest" if made and made <= {"f64", "f32"} else None


def exact(g, text):
    """What a run says about a law that broke, and why no float was right."""
    def one(m):
        line = next((t.split("\n")[int(m[2]) - 1] for f, t in zip(g.files, g.texts) if f == m[1]), "")
        why = no_float(set(re.findall(r"\b([iuf](?:8|16|32|64))\(", line.split("//")[0])))
        return f": {why}, {m[1]}:{m[2]}" if why else m[0]
    return re.sub(rf": {KINDS[FIT]}, ([^\s:]+):(\d+)", one, text)


def far_from_c(g):
    """A word that C gives and that becomes a float at once: `f64(clock())` works for 104 days, and then no float is equal to what a clock says in nanoseconds. No test runs that long."""
    from_c = [d[2] for d in map(plainly, g.fns("extern")) if d[4] in ("u64", "i64")]
    if not from_c:
        return
    asks = rf"\(?(?:\w+_)?(?:{'|'.join(map(re.escape, from_c))})\("
    one, two = re.compile(rf"\bf64\({asks}|\b(?:let|var) (\w+)\b[^=\n]*= *{asks}"), r"\bf64\(\(?(?:{})\b"
    lines = {i: t.split("\n") for i, t in enumerate(g.texts) if "f64(" in t and one.search(t)}
    rows = sorted((g.at_of(n), n) for n in g.order) if lines else []
    for (at, n), (end, _) in zip(rows, [*rows[1:], (0, 0)]):    # only what looks like it is read, as a build that finds all as it was reads nothing else
        text = "\n".join(lines.get(at >> 16, ())[(at & 0xffff) - 1:(end & 0xffff) - 1 if end >> 16 == at >> 16 and end else None])
        its = {m[1] for m in one.finditer(text)}
        if not its or None not in its and not re.search(two.format("|".join(its)), text) or (d := plainly(g.decls[n]))[0] not in ("fn", "pub"):
            continue
        its = lambda e: e[0] == "call" and e[2][0] == "name" and (f := plainly(g.decls.get(e[2][2], " ")))[0] == "extern" and f[4] in ("u64", "i64") and e[2][2]
        names = {x[2]: n for x in nodes(d[5]) if x[0] in ("let", "var") and x[4:] and x[4] and (n := its(x[4]))}
        for x in nodes(d[5]):
            if x[0] == "call" and x[2][0] == "name" and x[2][2] == "f64" and len(x[3]) == 1 and x[2][2] not in g.decls:
                e = x[3][0]
                if n := its(e) or e[0] == "name" and names.get(e[2]) and not any(y[0] == "bin" and y[2] in ("<", "<=", ">", ">=", "==", "!=") and e[2] in (z[2] for z in y[3:5] if z[0] == "name") for y in nodes(d[5])) and names[e[2]]:
                    yield f"{g.where(x[1])}: `f64(…)` of what {said(n)} gives stops once that is over 9,007,199,254,740,992 and no float is equal to it. `rounded(…)` takes the nearest one"


def stood_in(g, text, said):
    """The C of `ask` with a body for each function of C that nobody brought, or None if something else is wrong. Whoever writes a piece of a larger program has that C elsewhere, and most laws never
    get there. One that does breaks, with the values that led there, and the prover sees the same. `said` is what the linker says."""
    outside, names = {d[2]: d[1] for d in map(plainly, g.fns("extern"))}, sorted(missing(said))
    heads = {n: m[1] for n in names if (m := re.search(rf"^extern (.*\b{n}\(.*\));$", text, re.M))}
    if not names or not {*names} <= outside.keys() & heads.keys():
        return None
    if new := [n for n in names if f"{heads[n]} {{" not in text]:
        table = re.search(r"\bkinds\[\] = \{(.*?)\}", text, re.S)
        many = len(re.findall(r'"[^"]*"', table[1]))
        text = text[:table.end() - 1] + ', "this is a function of C, and nobody has it here"' * ("nobody has it here" not in table[1]) + text[table.end() - 1:]
        text += "".join(f"\n{heads[n]} {{ stops({(many - ('nobody has it here' in table[1]) << 24) + outside[n]}); }}" for n in new) + "\n"
    return text


def missing(said):
    """The functions that the linker doesn't find."""
    return {n for x in re.findall(r"\"_(\w+)\", referenced from|undefined (?:reference to|symbol:?) [`']?(\w+)", said) for n in x if n}


def one_root(args):
    """The first two of these that lie in the same thing, if one may change it."""
    def root(e):
        while e[0] != "name" and e[0] in PLACES:
            e = e[2]
        return e[2] if e[0] == "name" else None
    all_ = [(a[0] == "edit", a[2] if a[0] == "edit" else a) for a in (a[3] if a[0] == "label" else a for a in args)]
    return next(((a, b) for i, (edit, a) in enumerate(all_) for edit2, b in all_[i + 1:] if (edit or edit2) and root(a) and root(a) == root(b)), None)


def piece_of(e):
    """A place as its author wrote it, with the ends of a piece where they are easy to say."""
    end = lambda x: "" if x is None else str(x[2]) if x[0] in ("num", "name") else "…"
    return f"{piece_of(e[2])}[{end(e[3])}{'..+' if e[5] else '..<'}{end(e[4])}]" if e[0] == "cut" else shown(e)


def at_the_door(g, ds):
    """What stops a program before one of these functions begins, so that it is no check of the function and nobody asks about it."""
    ds = [d for d in ds if d[0] == "pub" and any(g.lies(mode, t) or g.flat(t) for mode, _, t in g.params(d))]
    ps, two = [(mode, t) for d in ds for mode, _, t in g.params(d)], lambda d: sorted(mode != "read" for mode, _, t in g.params(d) if g.lies(mode, t))
    what = ["a null"] * any(g.lies(*p) for p in ps) + ["two things that overlap, if one may change"] * any(len(x := two(d)) > 1 and x[-1] for d in ds) + ["a number that is no case"] * any(g.flat(t) for _, t in ps) + ["more than 2,147,483,647 elements or 4,000,000,000 bytes"] * any(loan(t) for _, t in ps)
    if ds:
        print(f"What C hands to {said(ds[0][2]) if len(ds) == 1 else f'{len(ds)} of these'} is looked at before that begins, and there the program stops at {', at '.join(what[:-1])}{' or at ' * bool(what[1:])}{what[-1]}")
