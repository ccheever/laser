"""One text for many types: `record Map[K, V]:`, and `fn get(m: Map[K, V], key: K) -> V or Missing:`. LLP 0068.008.

A capital letter alone stands for a type. For a function the types come from what it is given, and nobody writes them. For each set of types that is used there is a
copy: the words of the declaration once more, with the types in place of the letters. It is an ordinary function or record with a name of its own, so everybody else
sees nothing new. A copy that is never asked for is never looked at.

The library is in std/, and `use map` finds it there if there is no such file beside the program. Its names never get in the way of those of a program: they are other
names inside, and a program that has the same one means its own."""
import hashlib
import re
from collections import Counter
from functools import lru_cache
from pathlib import Path

import js_ts
from names import PLACES, facts, meet, nodes
from naming import ANY, LAWS, NOTHING, Names
from lists import MOVES
from program import called, holds, listed, loan, named, number, say, vec, waits
from share import STEPS
from syntax import TYPES, Far, Parser, Wrong, as_taken, own_names
from within import filled as filled_in, typed, unfilled

STD = Path(__file__).resolve().parent / "std"
PLANS = {}                                                  # what `names_of` came to
SAID = {}                                                   # what a name that nobody has written is called in a message
OURS = re.compile(r"\b(?:\w+__\w+|std_\w+)")
OTHERS = "inf", "nan", "unset", "text", "Luck"              # what the language has besides its functions
DEEPEST = 240                                               # letters in the name of a copy. Longer ones come from a type that needs another copy of itself for ever


def said(text):
    """The same text, with names as their author knows them."""
    def one(m):
        name, end = LAWS.match(m[0]).groups()
        return SAID.get(m[0]) or SAID.get(m[0].removeprefix("f_")) or SAID.get(name, name) + end
    return OURS.sub(one, text)


def outward(g, text, safe=str, before=""):
    """What goes to those who call this from another language. No other file changes what they see, so a name has its file in front only if they would see two that are the same. `safe` is what
    the other language makes of a name, and `before` stands in front of some. What the linker knows stays."""
    outer = g.plan.outer
    if not outer:
        return text
    find = re.compile(rf"__from_s\([^)]*\)|link_name = \"[^\"]*\"|(?:(?<![A-Za-z0-9])|(?<=\b{before}))(Shared|)({'|'.join(sorted(outer, key=len, reverse=True))})(At|Error|Columns|)(?![A-Za-z0-9])")
    there = Counter(outer[n] for n in {m[2] for m in find.finditer(text)} if n)

    def one(m):
        w = outer.get(m[2])
        if not w or w in g.decls or there[w] > 1 and m[2] not in g.plan.first.inside:
            return m[0]
        return m[1] + w + m[3] if m[1] or m[3] else safe(w)
    return find.sub(one, text)


# Files.
def names_of(g, path, moved=()):
    """What the words in each file of a program mean: see naming.py."""
    from body import OWN
    key = path.resolve(), bool(g.new), frozenset(moved)
    if key not in PLANS or not PLANS[key].still(g):         # nearly every build asks twice: kept.py, and then program.py
        PLANS[key] = Names(g, path, found, file_name, STD, {**dict.fromkeys(OTHERS), **OWN}, moved, g.new and g.new.path.stem)
    SAID.update({**PLANS[key].said, **SAID} if g.new else PLANS[key].said)      # a message is about the program, and not about the version before
    return PLANS[key]


def found(g, path, d):
    """Where `use NAME` leads: the file, the stem of its names, and the names that it may use from others. A library's own always have a stem, and otherwise only what was given something."""
    there, stem, given = path.parent / (d[2] + path.suffix), d[3] if d[4] else "", d[4]
    own = (there.exists() or js_ts.beside(there, lambda p: p.stat())[1] is not None) and there.resolve() != path.resolve()      # a file `map` that says `use map` means the library's
    if own and there.parent.resolve() != STD or not (STD / there.name).exists():
        return there, d[1], stem, given
    return STD / there.name, d[1], stem or f"std_{d[2]}_", given


def file_name(g, path):
    """What messages call a file."""
    return ("old " if g.new else "") + "std/" * (path.resolve().parent == STD) + path.name


def ours(g, at):
    """Is this in the library?"""
    return g.files[at >> 16].removeprefix("old ")[:4] == "std/"


def settle(g):
    """After all files are there: which functions are for many types."""
    for n in g.order:
        if g.decls[n][0] in ("fn", "pub", "extern"):
            for w in ends_of(g, n):
                g.ends_in.setdefault(w, []).append(n)
    for n in g.order:
        try:
            g.decls[n] = for_any(g, g.decls[n])
        except Wrong as e:
            g.errors.append(e)
    new = {}
    def plain(d):
        try:
            return unnamed(g, d)
        except Wrong as e:                                  # nothing says how something in a `with` is undone
            g.errors.append(e)
            return d
    for d in g.decls.values():
        new[id(d)] = plain(d)
    for n, d in g.decls.items():
        g.decls[n] = new[id(d)]
    g.fast = {n: plain(as_in(g, d)) for n, d in g.fast.items()}
    g.turned = {n: [plain(as_in(g, d)) for d in ds] for n, ds in g.turned.items()}


def ends_of(g, n):
    """What may stand behind a dot for this function: `leave`, and what a file is called that was given something."""
    return {n[len(g.stems.get(n, "")):], g.plan.outer.get(n, n)}


def as_in(g, d):
    """Another body for a function, or a block of it, where a word that the function has a parameter for means that one, as in the function itself."""
    plain, own = plainly(g.decls.get(d[2], " ")), g.views.get(g.first[d[1] >> 16], NOTHING).own
    takes = own_names(plain)
    names = {own[w]: w for w in takes if w in own}
    return (*d[:3], *as_taken(d[3:], names, takes)) if names else d


def unnamed(g, e, d=None, deep=0):
    """The same without the names in front of what calls are given, `f(x: 1)`, so that whoever looks at a call finds only one way to write it. What stands there comes in the order of the function
    anyway. A wrong name stays, for `bare` in body.py to tell. `d` is the function that this belongs to, and `deep` says how many `with` are around it."""
    if type(e) is not tuple and type(e) is not list:
        return e
    d = d or e
    what = e[0] if type(e) is tuple and len(e) == 4 and type(e[1]) is int else None      # a field may be called `call`, too
    if unfilled(e):
        e, deep = filled_in(g, e, typed(g, d), deep, d[0] == "anyfn"), deep + 1
    if what == "make" and isinstance(e[2], str) and type(e[2]) is not Far and g.decls.get(e[2], " ")[0] in ("fn", "pub", "extern", "anyfn"):
        what, e = "call", ("call", e[1], ("name", e[1], e[2]), [("label", x[1], n, x) for n, x in e[3]])
    if what == "call" and any(a[0] == "label" for a in e[3]):
        dot, name = e[2][0] == "dot", e[2][3] if e[2][0] == "dot" else e[2][2] if e[2][0] == "name" else None
        there = [plainly(g.decls[n]) for n in (g.ends_in.get(name, []) if dot else [name] if type(name) is not Far and name in g.decls else [])]
        rows = [[n for _, n, _ in d[3]][dot:] for d in there if d[0] in ("fn", "pub", "extern")]
        right = lambda i, a: a[0] == "label" and rows and all(i < len(r) and r[i] == a[2] for r in rows)
        e = *e[:3], [a[3] if right(i, a) else a for i, a in enumerate(e[3])]
    new = [unnamed(g, x, d, deep) if type(x) is tuple or type(x) is list else x for x in e]
    return new if type(e) is list else tuple(new)


def for_any(g, d):
    """A declaration as others see it: a function that takes any type is `anyfn`."""
    if d[0] not in ("fn", "pub", "law", "extern"):
        return d
    seen = list(dict.fromkeys(x for _, _, t in d[3] for x in letters(g, t, d[1])))
    gives = [x for x in letters(g, d[4], d[1]) if x not in seen]
    if odd := next((x for x in seen + gives if type(x) is Far and (d[0] != "fn" or x in x.never.others)), None):       # it could be a type of a file that isn't used here
        return d if d[0] == "law" else odd.refuse()         # what is wrong in a law is said when somebody asks for it
    if (seen or gives) and d[0] != "fn":
        raise Wrong(d[1], f"{'C' if d[0] != 'law' else 'a law'} has to know what {(seen + gives)[0]} is, so write a type here")
    if gives:
        raise Wrong(d[1], f"nothing that {said(d[2])} takes says what {gives[0]} is")
    if not seen and not any(function(t) for _, _, t in d[3]):
        return d
    if d[6:] != ("inline",) and (odd := next((n for _, n, t in d[3] if function(t) and t[3:]), None)):
        raise Wrong(d[1], f"only an `inline fn` can be given a function that changes something, as {odd} does")
    if g.waits(d):
        raise Wrong(d[1], "a function that waits can't be for any type")
    return "anyfn", d[1], d[2], seen, d


def function(t):
    return isinstance(t, tuple) and t[0] == "fn"


def modes(t):
    """How the function with this type is given each of what it takes."""
    return t[3] if t[3:] else ("read",) * len(t[1])


def base(g, t):
    """The name of the record that this type is written with."""
    n = t if isinstance(t, str) else t[1] if t[0] == "of" or t[0] == "array" and any_record(g, t[1]) else None
    return n if n in g.decls and g.decls[n][0] in ("struct", "anystruct") else None


def any_record(g, t):
    return isinstance(t, str) and t not in TYPES and t != "text" and g.decls.get(t, " ")[0] == "anystruct"      # a function may be called `u32`, and would be asked here for its own type


def parts(g, t):
    """The types that a type is made of, as it was written."""
    if t[0] == "of":
        return t[2]
    if t[0] == "fn":
        return *t[1], *[t[2]] * (t[2] is not None)
    if t[0] == "array" and any_record(g, t[1]):             # Pool[T] was read as an array of T pools
        return (t[2][2] if t[2][0] == "name" else None,)
    return [x for x in t[1:3 if t[0] == "or" else 2] if x is not None]


def letters(g, t, at):
    """The letters in a type that stand for one, in order. If a program has a type with such a name, it means that one."""
    if t is None:
        return []
    if isinstance(t, str):
        return [t] if len(t) == 1 and t.isupper() and (type(t) is Far or t not in g.decls or g.decls[t][0] not in ("struct", "anystruct", "enum", "type") or ours(g, at)) else []
    return [x for y in parts(g, t) if y is not None for x in letters(g, y, at)]


@lru_cache(None)
def of_lanes():
    """What each vector can do by itself."""
    import lanes                                            # not above, because that file needs this one
    return {*lanes.LANEWISE, *lanes.COMPARE, *lanes.MIX, *lanes.NONE, *lanes.OTHER, "pick", "order"}


def plainly(d):
    """The function that a declaration is about, also if it is for many types."""
    return d[4] if d[0] == "anyfn" else d


def meant_in(g, names):
    """Declarations that a tree may mean. `x.f(a)` says only `.f`, and which one that is depends on what x is."""
    return {m for n in names if type(n) is not Far for m in ((g.ends_in.get(n[1:]) or [n[1:]] * (n[1:] in g.copies)) if n[:1] == "." else [str(n)]) if m in g.decls}


def edits_in(g, tree):
    """The places that something in here hands over to be changed: `f(edit x)`, and `x.f()`, which is the same. Nobody knows here what x is, so a name that could mean such a function is enough."""
    for x in nodes(tree):
        if x[0] in ("edit", "shared"):
            yield x[2]
        elif x[0] == "call" and x[2][0] == "dot":
            f = x[2][3]
            takes = (plainly(g.decls[n])[3] for n in meant_in(g, ["." + f]) if plainly(g.decls[n])[0] in ("fn", "pub", "extern"))
            if f in MOVES or f in STEPS and f != "load" or any(p and p[0][0] in ("edit", "shared") for p in takes):
                yield x[2][2]


def gets_to_c(g, d, name, shared=True):
    """Does what this function is lent under this name get to C, however many calls lie between, as `shared` or else in another way? A name for a part of it counts as the whole, and `x.f()` as every f.
    As `shared` it may also get to instructions, which can keep it as well. Gives who it is that gets it."""
    todo, seen = [(plainly(d), name)], set()
    while todo:
        d, name = todo.pop()
        if d[0] == "extern" and (shared or g.cname(d) == d[2]) or shared and d[2] in g.raw and not facts(d[5], "undone"):       # or else they keep it until a block ends
            return d
        if (d[2], name) in seen or d[0] not in ("fn", "pub"):
            continue
        seen.add((d[2], name))
        others = {n for _, n, _ in d[3]} - {name}
        for x in nodes(d[5]):
            if x[0] != "call":
                continue
            by_dot = x[2][0] == "dot"
            args = [("shared" if shared else "edit", x[1], x[2][2])] * by_dot + [a[3] if a[0] == "label" else a for a in x[3]]
            for i, a in enumerate(args):
                root = a[2] if a[0] == "shared" else None
                while root and root[0] in ("dot", "at", "cut", "as"):
                    root = root[2]
                if root and root[:1] == ("name",) and root[2] not in others if shared else a[0] != "shared" and any(y[0] == "name" and y[2] not in others for y in nodes(a)):
                    for n in meant_in(g, ["." + x[2][3]] if by_dot else [x[2][2]] if x[2][0] == "name" else []):
                        f = plainly(g.decls[n])
                        for mode, n2, t in f[3][i:i + 1]:
                            if (mode == "shared") == shared and not (mode == "read" and (number(t) or t == "bool")):       # a word is handed over as it is, and no place with it
                                todo.append((f, n2))
    return None


def leads_to(g, name, fast=False):
    """All that this function calls, however indirectly, as it was compiled. With `fast`, also by way of fast bodies."""
    names = {g.cname(d): n for n, d in g.decls.items() if d[0] in ("fn", "pub")}
    out, todo = set(), [name] + [name + "_fast"] * fast
    while todo:
        more = {names[c] for c in g.function(g.decls[todo.pop()])["calls"] if c in names}
        more = (more | {m + "_fast" for m in more if fast and m in g.fast}) - out
        out |= more
        todo += more
    return out


def twin(g, name):
    """What this function was in the version before, if there was one: a copy is made there too."""
    base_, types = g.copies.get(name, (name, ()))
    d = g.old.decls.get(twins(g).get(base_, base_))
    return copy(g.old, d, types_of(d, types), d[1]) if d and d[0] == "anyfn" and name in g.copies else d if name not in g.copies else g.old.decls.get(name)


def called_before(g, name, at):
    """What `old.f` calls that stands here: what `f` meant in this file, or the only one there was if the file is new."""
    mine = g.views.get(g.first[at >> 16], NOTHING)
    then = next((u for u in g.old.plan.units.values() if (u is g.old.plan.first) == (mine is g.plan.first) and u.stem == mine.stem and (mine is g.plan.first or u.path.name == mine.path.name)), None)
    every = [n for n in g.old.plan.all_called(name) if g.old.decls[n][0] in ("fn", "pub", "extern", "anyfn")]
    if then and (type(n := then.means(name, at)) is Far or n in g.old.decls):
        return n
    if len(every) > 1:
        raise Wrong(at, f"before there were several, {' and '.join(sorted(map(said, every)))}, and this file wasn't there. Say this in the file of the one that you mean")
    return every[0] if every else name


def twins(g):
    """What each function was called in the version before. It was in the file with the same name, or it is the only one that is called so and has gone from another. None if there wasn't any."""
    if g.twins is None:
        new, old = ({("" if u is p.plan.first else u.path.name, u.stem, w): n for u in p.plan.units.values() for w, n in u.called.items() if u.has[w][1] in ("fn", "pub")} for p in (g, g.old))
        g.twins = {n: old.pop(k) for k, n in new.items() if k in old}
        came, went = {}, {}
        for out, those in (came, {k: n for k, n in new.items() if n not in g.twins}), (went, old):
            for (_, _, w), n in those.items():
                out.setdefault(w, []).append(n)
        g.twins.update((n, went[w][0] if len(ns) == len(went.get(w, ())) == 1 else None) for w, ns in came.items() for n in ns)
    return g.twins


def once_each(g, told, all_):
    """What `stops` says of these functions: for copies that have the same to say only once, and of the library only if somebody asks."""
    same, more = {}, {}
    for d, what in told:
        if ours(g, d[1]) and not all_:
            more.setdefault(Path(g.files[d[1] >> 16]).stem, set()).add(d[1])
        else:
            same.setdefault((d[1], what), []).append(d[2])
    for (at, what), names in same.items():
        yield said(f"{g.where(at)} {names[0]}{f', and {len(names) - 1} other cop' + ('y' if len(names) == 2 else 'ies') if names[1:] else ''}: {what}")
    if more:
        yield f"{', '.join(f'{len(ats)} in {n}' for n, ats in more.items())}: functions of the library that have a check which may fail. `--in {','.join(more)}` lists them"


def one_of(g, only):
    """The functions that somebody asks for by name: of one for many types, every copy that there is."""
    copies, out = [c for c in g.copies if g.decls[c][0] == "fn"], []
    for n in only:
        there = [x for x in g.plan.all_called(n) if g.decls[x][0] in ("fn", "pub", "anyfn")]
        made = [c for x in there for c in ([c for c in copies if g.copies[c][0] == x] if g.decls[x][0] == "anyfn" else [x])]      # of one for many types, every copy that there is
        out += made or there or [c for c in copies if n in called_by(g, c)] or [n]
    return list(dict.fromkeys(out))


def all_named(g, only):
    """The laws that somebody asks for by name, also those that are made of a function."""
    out = []
    for n in only:
        name, end = LAWS.match(n).groups()
        out += g.plan.all_called(n) or [x + end for x in g.plan.all_called(name)] or [n]
    return list(dict.fromkeys(out))


def called_by(g, n):
    """All that an author may call this one."""
    return {n, said(n), *((g.copies[n][0], said(g.copies[n][0])) if n in g.copies else ())}


# Copies.
def written(t):
    """A type that is known, as the parser would have given it."""
    if t is None or isinstance(t, str):
        return t
    return t[1] if t[0] in ("struct", "enum") else say(t) if vec(t) else (t[0], written(t[1]), *t[2:])


def short(t):
    """A type as a part of a name in C."""
    if isinstance(t, str):
        return t
    return t[1].removeprefix("std_") if t[0] in ("struct", "enum") else say(t) if vec(t) else short(t[1]) + ("_l" if t[0] == "list" else f"_{t[2]}")


def words(t, at):
    """A type as tokens."""
    if isinstance(t, str) or t[0] in ("struct", "enum") or vec(t):
        n = t if isinstance(t, str) else t[1] if not vec(t) else say(t)
        return [("id", n, at, False, n)]
    return [*words(t[1], at), ("op", "[", at, False, "["), ("op", "+", at, False, "+") if t[0] == "list" else ("num", str(t[2]), at, False, str(t[2])), ("op", "]", at, False, "]")]


class Given(str):
    """The name of a function that was filled in for a parameter. In the copy something else may have the same name, and it isn't meant."""


def told(d, by):
    names = {n: said(say(t)) for n, t in by.items()}
    return ", ".join(f"{n} = {t if len(t) < 80 else t[:40] + '…'}" for n, t in names.items())


def copy(g, d, by, at):
    """The declaration with these types in place of its letters, which is one of many from now on. `at` is who wants it, and hears of all that is wrong with it."""
    before = len(g.errors)
    new, fresh = declare(g, d, by, at)
    if fresh:
        try:
            g.declared(new) if d[0] == "anystruct" else g.function(new)
        except Wrong as e:
            g.errors.append(e)
    wrong, g.errors[before:] = g.errors[before:], []
    if wrong:                                               # the first is enough: the others are nearly always of the same kind
        e, here = wrong[0], f"{g.where(wrong[0].at)} with {told(d, by)}"
        what, first = getattr(e, "begins", (e.what, here))
        e = Wrong(at, f"{what}, {first}" + (f", for {here}" if first != here else ""))      # where it is, and what the author has called. What lies between says little
        e.begins = what, first
        if d[0] == "anystruct":
            raise e
        g.errors.append(e)
        g.made.setdefault(g.cname(new), {"gives": None, "record": [], "places": {}, "calls": set(), "text": ""})["wrong"] = True
    return new


def led(g, seen, e):
    """What a call leads to, with its types filled in, and what it is given, or a record that is being made and nothing. None if this is no such thing. Only body.py knows, so `seen` is what
    it said: see `Seen` in lower.py. That was in a program aside, so what is made for some types is made in this one now, as the plain body does it a little later."""
    got = seen.get((id(e), "leads"))
    if got:
        bring(g, seen["copies"], got[0], e[1])
    return got


def bring(g, copies, name, at):
    if name in copies and name not in g.copies:
        base, types = copies[name]
        for n in sorted(named([written(t) for t in types])):
            bring(g, copies, n, at)
        copy(g, g.decls[base], types_of(g.decls[base], types), at)


def plain_word(g, name, at):
    """A word that the language brings along, like `min`, or None if a function of the program has that name and is meant. What the compiler writes itself says `$min`, so it never means
    something of the program."""
    return name[1:] if name[:1] == "$" else None if name in g.decls and (type(name) is Given or not ours(g, at)) else name


def surely(g, name, args, at):
    """A function of the program that is called without a dot. If it takes a record first, it may be called like one of the language, and some of those take any record."""
    word_ = g.plan.outer.get(name, name)
    if word_ in ANY and len(args) == ANY[word_] and type(name) is not Given and not ours(g, at):
        raise Wrong(at, f"this could be the {word_} of the language, or the one at {g.where(g.decls[name][1])}. Say `x.{word_}({'…' if len(args) > 1 else ''})` if you mean that one, or give it another name")
    return name


def unsure(g, name, at):
    """In the library, is this a name of the program? It may be a function that somebody has filled in there, or one that has the name of something that the language brings along, and then
    the library means that. body.py can tell, and whoever follows a call without it rather doesn't."""
    return ours(g, at) and name in g.decls and name[:4] != "std_" and name not in g.copies


def filled(d, by, name, tokens, first, last):
    """The declaration with the types in place of its letters."""
    out, i = [], first
    while i < last:
        kind, w, here, top, was = tokens[i]
        if w == d[2] and i <= first + 2 and tokens[i - 1][4] in ("fn", "record"):
            out.append((kind, name, here, top, name))
            if d[0] == "anystruct":                         # behind its letters
                while tokens[i][1] != "]":
                    i += 1
        elif kind == "id" and was in by and was not in d[3] and tokens[i - 1][1] == "." and tokens[i + 1][1] == "(":      # `x.f()` is `f(x)`
            out.append((kind, w, here, False, Given(by[was])))
        elif kind == "id" and w in by and tokens[i - 1][1] != "." and (tokens[i + 1][1] != ":" or w in d[3] and tokens[i - 1][1] not in ("(", ",", "{", ";")):      # `f:` and `(T:` are fields, and `-> T:` a type
            out += words(by[w], here) if w in d[3] else [(kind, Given(by[w]), here, False, by[w])]
        elif kind == "id" and w in by and tokens[i - 1][1] in ("(", ",") and tokens[i + 1][1] == ":" and tokens[i + 2][1] in (",", ")"):      # `f:` is short for `f: f`
            out += [tokens[i], tokens[i + 1], (kind, Given(by[w]), here, False, by[w])]
            i += 1
        else:
            out.append(tokens[i])
        i += 1
    p = Parser("", 0)
    p.t = [*out, ("op", ";", d[1], False, ";"), ("end", "the end", d[1], True, "the end")]
    new = p.declaration()
    if d[0] == "anyfn":                                     # a key that is only read may be a piece of what is kept as a list
        loans = lambda mode, t, raw: ("loan", written(by[raw][1])) if mode == "read" and isinstance(raw, str) and raw in by and listed(by[raw]) else t
        new = (*new[:3], [(m, n, loans(m, t, raw)) for (m, n, t), (_, _, raw) in zip(new[3], d[4][3]) if not function(t)], *new[4:])
    return new


def only_lent(g, e):
    """The same without `edit` where a function that was filled in only reads what others in its place may change."""
    if type(e) is not tuple and type(e) is not list:
        return e
    new = [only_lent(g, x) if type(x) is tuple or type(x) is list else x for x in e]
    if len(e) == 4 and e[0] == "call" and e[2][0] == "name" and type(e[2][2]) is Given and e[2][2] in g.decls:
        modes = [mode for mode, _, _ in plainly(g.decls[e[2][2]])[3] or ()] if plainly(g.decls[e[2][2]])[0] in ("fn", "pub", "extern") else []
        new[3] = [x[2] if x[0] == "edit" and i < len(modes) and modes[i] == "read" else x for i, x in enumerate(new[3])]
    return new if type(e) is list else tuple(new)


def types_of(d, types):
    """What each letter stands for, and each function that is filled in."""
    return dict(zip(d[3] if d[0] == "anystruct" else [*d[3], *(n for _, n, t in d[4][3] if function(t))], types))


def with_types(name, types):
    return f"{said(name)}[{', '.join(said(say(t)) for t in types)}]"


def odd(g, name):
    """Could what the text calls so be a name that was put together?"""
    return g.in_text(name) and bool(re.search(r"__|^_|_$|_l$|_\d+$", name) or name[:4] == "std_" and name[4:] in TYPES or g.in_text(f"std_{name}"))


def unclear(g, t):
    """Would the name of a copy leave open which type this is? `Two[X, Y__Z]` and `Two[X__Y, Z]` would look the same there, and so would a list of X and a record `X_l`, or `Box[u32][4]` and `Box[u32[4]]`. This may only
    depend on what the text says, and not on which copies there are by now: a build that keeps parts makes them in another order, and has to come to the same names."""
    many = isinstance(t, tuple) and t[0] in ("list", "array")
    while isinstance(t, tuple) and t[0] in ("list", "array"):
        t = t[1]
    n = t if isinstance(t, str) else t[1] if t[0] in ("struct", "enum") else ""
    return odd(g, n) or many and "__" in n


def declare(g, d, by, at):
    """This copy among the declarations, and whether it is new there."""
    name = d[2] + "".join("__" + short(t) for t in by.values())
    if odd(g, d[2]) or g.in_text(name) or any(unclear(g, t) for t in by.values()):
        name += "_" + hashlib.sha256(repr(tuple(by.values())).encode()).hexdigest()[:8]
    if g.taken(name):
        if g.copies.get(name) != (d[2], tuple(by.values())):
            raise Wrong(at, f"there is something called {name} already")
        return g.decls[name], False
    if len(name) > DEEPEST:
        raise Wrong(at, f"{said(d[2])} would need copies of itself without an end")
    if waits_for(g, by):
        raise Wrong(at, f"{said(d[2])} would keep something that waits")
    SAID[name] = with_types(d[2], by.values())
    g.copies[name], g.stems[name] = (d[2], tuple(by.values())), g.stems.get(d[2], "")
    g.add_copy(name, d, by)
    return g.decls[name], True


def side_by_side(g, new, plain):
    """Which block of a copy is which block of the text."""
    if isinstance(new, (tuple, list)) and isinstance(plain, (tuple, list)):
        if isinstance(new, list):
            g.same_block[id(new)] = id(plain)
        for x, y in zip(new, plain):
            side_by_side(g, x, y)


def adopt(g, other):
    """The copies that another reading of the same program came to, before anybody here has compiled anything."""
    for name, (whose, types) in other.copies.items():
        declare(g, g.decls[whose], types_of(g.decls[whose], types), 0)


def waits_for(g, by):
    return any(isinstance(t, tuple) and t[0] == "struct" and g.decls[t[1]][0] in ("fn", "pub") for t in by.values())


def record_type(g, t, at, here):
    """`Map[u32, u8[+]]` as the record that it is, or None if this is something else."""
    if isinstance(t, str):
        d = g.decls.get(t)
        if d and d[0] == "anystruct":
            raise Wrong(at, f"{said(d[2])} is for many types, so say which: {said(d[2])}[{', '.join(d[3])}]")
        return None
    if t[0] != "of" and not (t[0] == "array" and any_record(g, t[1]) and not isinstance(t[2], int)):
        return None
    d, some = g.decls.get(t[1], " "), parts(g, t)
    if d[0] != "anystruct":
        raise Wrong(at, f"{said(t[1])} is no record with letters for types")
    if len(some) != len(d[3]):
        raise Wrong(at, f"{said(d[2])} takes {len(d[3])} types: {said(d[2])}[{', '.join(d[3])}]")
    if None in some:
        raise Wrong(at, f"what stands behind {said(d[2])} has to be a type")
    by = {}
    for n, x in zip(d[3], some):
        x = g.type(x, at, here)
        if loan(x):
            raise Wrong(at, f"{said(d[2])} keeps its {n}, and nothing can keep a loan. Write {say(('list', x[1]))}, which can be asked for with any {say(x)}")
        by[n] = g.part(x, at, n)
    return "struct", copy(g, d, by, at)[2]


# What the letters of a function stand for.
def tidied(g, t):
    """`fn tidy(edit r: R)`, in the file of a record, puts right what a law is given, where the facts of the record can't say all: a law gets no map that leads its keys astray.
    For a second record R in that file it is `tidy_r`."""
    whose = g.copies.get(t[1], (t[1],))[0]
    its = home(g, whose).called
    for n in "tidy", f"tidy_{whose[len(g.stems.get(whose, '')):].lower()}":
        d = g.decls.get(its[n], " ") if n in g.ends_in and n in its else " "
        params = plainly(d)[3] if d[0] in ("fn", "anyfn") else ()
        if len(params) == 1 and params[0][0] == "edit" and base(g, params[0][2]) == whose:
            if d[0] == "anyfn":
                by = {}
                learn(g, params[0][2], t, by, set(), d[3])
                d = copy(g, d, {x: by[x] for x in d[3]}, d[1])
            if g.function(d) and not g.made.get(g.cname(d), {}).get("wrong"):
                g.tidies[t] = g.cname(d)
                return [f"{g.cname(d)}(&x);"]
    return []


def takes(g, d, t):
    """Does this function take such a record, or a vector, or a list, first?"""
    raw = next((t for _, _, t in plainly(d)[3]), None)
    if listed(t):                                           # that can be lent as `u8[]` too
        raw, any_ = (raw, True) if letters(g, raw, d[1]) else (g.type(raw, d[1]), False)
        return (listed(raw) or loan(raw)) and (any_ or raw[1] == t[1])
    if raw is None or function(raw):
        return False
    return base(g, raw) == g.copies.get(t[1], (t[1],))[0] or isinstance(raw, str) and (bool(letters(g, raw, d[1])) or g.type(raw, d[1]) == t)


def home(g, name):
    """The file that a declaration stands in."""
    return g.views.get(g.first[g.decls[name][1] >> 16], NOTHING)


def tidiers(g, params):
    """All the functions `tidy` that what a law is given goes through, by the names that C has for them."""
    out, seen, todo = set(), set(), [t for _, _, t in params]
    while todo:
        t = todo.pop()
        if not isinstance(t, tuple) or t in seen:
            continue
        seen.add(t)
        if t[0] == "struct":
            out |= {g.tidies[t]} if tidied(g, t) else set()
            todo += [x for _, x in g.fields(t)]
        elif t[0] == "enum":
            todo += [x for _, fs in g.cases(t) for _, x in fs]
        else:
            todo += t[1:]
    return out


def learn(g, raw, t, by, sure, mine, inside=False):
    """Look at what is given for a parameter. False if it can't be that."""
    if raw is None:
        return t is None
    if isinstance(raw, str) and raw in mine:
        t = ("list", t[1]) if loan(t) else t                # who keeps it keeps a list
        if raw not in by or not inside and raw not in sure and number(t) and number(by[raw]) and holds(t, by[raw]):
            by[raw] = t
        if inside:
            sure.add(raw)
        return True
    if isinstance(raw, str) or raw[0] == "fn":
        return True                                         # the call itself looks at that
    if raw[0] == "of" or raw[0] == "array" and any_record(g, raw[1]):
        name, types = g.copies.get(t[1], (None, ())) if isinstance(t, tuple) and t[0] == "struct" else (None, ())
        return name == g.decls[raw[1]][2] and all(learn(g, x, y, by, sure, mine, True) for x, y in zip(parts(g, raw), types))
    if raw[0] == "or":
        return isinstance(t, tuple) and t[0] == "or" and t[2] == g.type(raw[2]) and learn(g, raw[1], t[1], by, sure, mine, inside)
    if raw[0] in ("loan", "list", "array"):
        return isinstance(t, tuple) and t[0] in ("loan", "list", "array") and learn(g, raw[1], t[1], by, sure, mine, True)
    return True


def readable(g, raw):
    """A type as its author wrote it."""
    if raw is None or isinstance(raw, str):
        return said(raw or "nothing")
    if raw[0] == "fn":
        return f"fn({', '.join('edit ' * (mode == 'edit') + readable(g, x) for mode, x in zip(modes(raw), raw[1]))})" + (" " + "-> " * (raw[2][0] != "or" or raw[2][1] is not None) + readable(g, raw[2]) if raw[2] is not None else "")
    if raw[0] == "of" or raw[0] == "array" and any_record(g, raw[1]):
        return f"{said(raw[1])}[{', '.join(readable(g, x) for x in parts(g, raw))}]"
    if raw[0] == "or":
        return (f"{readable(g, raw[1])} " if raw[1] is not None else "") + f"or {readable(g, raw[2])}"
    return f"{readable(g, raw[1])}[{'+' if raw[0] == 'list' else '' if raw[0] == 'loan' else '…'}]"


def given(t):
    """What a number beside this is: `find(x) == 3` asks about what `find` gives if it doesn't fail."""
    return t[1] if isinstance(t, tuple) and t[0] == "or" else t


class Generic:
    """A part of Body: calls of functions for many types, and `x.f(a)` for `f(x, a)`."""

    def what_type(self, e, want=None):
        """The type of what stands here, without doing it. Once for each place, or calls inside of calls would take for ever."""
        if (id(e), want) not in self.typed:
            n, fixed = self.n, set(self.fixed)
            place = e[0] in PLACES and self.const(e) is None and not self.is_case(e) and not self.odd_one(e)
            self.allowed = e if place else None             # this only looks, also at what threads share
            t = self.dry(lambda: self.place(e).t if place else self.expr(e, want)[0])
            self.n, self.fixed = n, fixed
            self.typed[id(e), want] = e, t
        return self.typed[id(e), want][1]

    def copy_for(self, g, d, args, at):
        """The copy that this call needs, and what is left to give to it: a function is filled in and not handed over."""
        plain, mine, by, sure = d[4], d[3], {}, set()
        params, name = plain[3], said(d[2])
        if len(params) != len(args):
            self.fail(at, f"{name} takes {len(params)}, not {len(args)}")
        bare = [a[2] if a[0] in ("edit", "shared") else a for a in self.bare([n for _, n, _ in params], args)]
        lone = lambda raw: isinstance(raw, str)
        some = [(raw, a, n) for (_, n, raw), a in zip(params, bare) if not function(raw) and letters(g, raw, d[1])]
        for raw, a, n in sorted(some, key=lambda x: (lone(x[0]), self.light(x[1]))):       # first what can only be one thing, and numbers last
            if lone(raw) and raw in by and (raw in sure or self.light(a)):
                continue
            if not lone(raw) and set(letters(g, raw, d[1])) <= sure:
                continue
            t = self.what_type(a)
            if t is None or vec(t) and not lone(raw) or isinstance(t, tuple) and t[0] == "or":
                self.fail(a[1], f"{n} is {readable(g, raw)}, and this " + ("gives nothing" if t is None else "can fail, so look at that first" if t[0] == "or" else f"is {say(t)}"))
            if not learn(g, raw, t, by, sure, mine):
                self.fail(a[1], f"{n} is {readable(g, raw)}, and this is {said(say(t))}")
        for (_, n, raw), a in zip(params, bare):
            if function(raw):
                by[n] = self.filled_in(g, n, raw, a, by, mine, d[1])
        for x in mine:
            if x not in by:
                self.fail(at, f"nothing that {name} is given says what {x} is")
        for n in [x for x in by if x in mine and isinstance(by[x], tuple) and by[x][0] == "or"]:
            self.fail(at, f"{n} can't be {say(by[n])}")
        new = copy(g, d, {**{x: by[x] for x in mine}, **{n: by[n] for _, n, raw in params if function(raw)}}, at)
        return new, [a for (_, _, raw), a in zip(params, args) if not function(raw)]

    def filled_in(self, g, n, raw, a, by, mine, there):
        """A function that is given to another one, which stands `there` and whose letters these are. It has to be one that has a name."""
        d = g.decls.get(a[2], " ") if a[0] == "name" and (isinstance(a[2], Given) or not self.find(a[2])) else " "
        if d[0] not in ("fn", "pub", "extern", "anyfn"):
            self.fail(a[1], f"{n} is the name of a function, {readable(g, raw)}")
        f = d[4] if d[0] == "anyfn" else d
        if len(f[3]) != len(raw[1]):
            self.fail(a[1], f"{n} is {readable(g, raw)}, and {said(d[2])} takes {len(f[3])}")
        for has, (mode, x, _) in zip(modes(raw), f[3]):
            if mode not in ("read", has):                   # who only reads may be given what others change
                self.fail(a[1], f"{n} is only given what it may read, and {said(d[2])} changes something" if not raw[3:] else f"{n} is {readable(g, raw)}, and {said(d[2])} takes `{mode} {x}`")
        if d[0] == "anyfn":                                 # it finds its own types where it is called
            return d[2]
        for want, (_, _, t) in zip([*raw[1], raw[2]], [*f[3], (0, 0, f[4])]):
            t = self.g.type(t, a[1]) if t is not None else None
            same = learn(g, want, t, by, set(), mine) if letters(g, want, there) or want is None or t is None else (w := g.type(want, a[1])) == t or number(t) and number(w) and holds(w, t)
            if not same or want in by and by[want] != (("list", t[1]) if loan(t) else t) and not (number(t) and number(by[want]) and holds(by[want], t)):
                self.fail(a[1], f"{n} is {readable(g, raw)}" + (f" with {told(d, {k: v for k, v in by.items() if k in mine})}" if by else "") + f", and {said(d[2])} {'gives' if want is raw[2] else 'takes'} {said(say(t))}")
        return d[2]

    def by_dot(self, f):
        """`x.f(a)` is `f(x, a)`: the name of that function, and `x` as it is handed over. For a record it is first looked for in the file that has the record."""
        g, name = self.g, f[3]
        if type(name) is not Given and name not in g.ends_in and not (g.copies and name not in MOVES) and name not in g.views.get(g.first[f[1] >> 16], NOTHING).own:
            return None
        t = self.what_type(f[2])
        if t is None:
            return None
        view, shared = g.views.get(g.first[f[1] >> 16], NOTHING), False
        if name in (of_lanes() if vec(t) else MOVES if listed(t) else ()) or name in STEPS and (shared := self.shared_place(f[2])):
            d = name in view.beside and g.decls.get(view.beside[name])      # one of this file, or of one that it uses
            if d and d[0] in ("fn", "pub", "extern", "anyfn") and plainly(d)[1] != self.d[1] and takes(g, d, t):      # in itself it would call itself for ever
                self.fail(f[1], f"each {'shared ' * bool(shared)}{say(t)} has {name}, and there is a function of that name at {g.where(d[1])}. `{name}(…)` without the dot is the function")
            return None
        its = home(g, t[1]) if isinstance(t, tuple) and t[0] == "struct" else NOTHING
        dots = its.words if view.inner else its.dots      # what others may say behind a dot
        near = [name] if type(name) is Given else [its.called[name]] if name in dots else []      # the file of the record comes first, and then the one that asks
        if type(name) is not Given and (not view.library or name in view.own or not view.stem):       # a file of the library means its own functions, whatever the program calls the same
            mine = view.means(name, f[1])
            near += [mine] * (mine not in near and not (near and type(mine) is Far))
        there = [d for n in near if (d := g.decls.get(n)) and d[0] in ("fn", "pub", "extern", "anyfn")]
        d = there[0] if there else None
        params = d and plainly(d)[3]
        if len(there) > 1 and takes(g, there[1], t):
            self.fail(f[1], f"{name} is at {g.where(d[1])} and at {g.where(there[1][1])}, and both take {said(say(t))}. `{name}(…)` without the dot is the second one")
        if not params:
            if its.library:
                stem = its.stem
                its = [n[len(stem):] for n, s in g.stems.items() if s == stem and n not in g.copies and n[len(stem):] in dots and (p := plainly(g.decls[n])[3:4]) and g.decls[n][0] in ("fn", "anyfn") and p[0] and base(g, p[0][0][2])]
                self.fail(f[1], f"there is no {name} for {said(say(t))}. There is {', '.join(its)}")
            return None
        return d[2], (params[0][0], f[1], f[2]) if params[0][0] != "read" else f[2]

    def meant(self, e, want):
        """A record that is being made, with its types: those that are wanted here, or those of what goes into it."""
        g, name = self.g, e[2]
        d = g.decls.get(name, " ") if isinstance(name, str) else " "
        if not isinstance(name, str) or d[0] == "struct" and d[2] != name:
            return (*e[:2], g.type(name, e[1], self.find)[1] if d[0] != "struct" else d[2], *e[3:])
        if d[0] != "anystruct":
            return e
        if isinstance(want, tuple) and want[0] == "struct" and g.copies.get(want[1], (None,))[0] == d[2]:
            return (*e[:2], want[1], *e[3:])
        by, sure, fields = {}, set(), {n: t for n, _, t in d[4][3]}
        for n, x in sorted(e[3], key=lambda y: self.light(y[1])):
            if n in fields and not (x[0] == "list" and not x[2]):
                learn(g, fields[n], self.what_type(x), by, sure, d[3])
        if set(d[3]) - set(by):
            self.fail(e[1], f"nothing here says what {min(set(d[3]) - set(by))} is, so write {said(d[2])}[{', '.join(d[3])}](…) with the types")
        return (*e[:2], copy(g, d, {n: by[n] for n in d[3]}, e[1])[2], *e[3:])

    # What a message says about it.
    def elsewhere(self, d, at):
        """Where a function is, if not in this file."""
        return f" ({self.g.where(d[1])})" if d[1] >> 16 != at >> 16 else ""

    def who_changes(self, root, way, later):
        """The end of a message: what is called in one of these arguments and changes that place."""
        for x in nodes(later):
            if x[0] == "call" and x[2][0] in ("name", "dot") and any(p.root == root and meet(way, p.way) != "no" for p in self.lent_by(x)):
                f = x[2][2] if x[2][0] == "name" else x[2][3]
                return f"{f}, further on in this call, changes that. So give it a name first: `let x = {f}(…)`"
        return "something further on in this call changes that. So give that a name first, with `let`"

    def lent_by(self, call):
        """The places that a call lends to be changed. Nothing has happened after this."""
        for e in edits_in(self.g, call):
            if e[0] in PLACES:
                try:
                    yield self.dry(lambda: self.place(e))
                except Wrong:
                    pass
