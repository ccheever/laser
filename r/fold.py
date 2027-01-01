"""Copies for other types that are equal in C are there once. LLP 0068.008.

A map whose keys are the ids of users and one whose keys are the ids of posts are two for S, and the same for C if both ids are one u32. So before the C goes out, a type,
helper or copy that says the same as another one goes away, and its name with it. What is the same is only what has the same text: a check in there also names the same line.
Which name stays depends on names only, and not on the order in which anything was compiled."""
import hashlib
import re

WORDS, KEPT = re.compile(r"[A-Za-z_]\w*"), re.compile(r'((?:NAMED|CALLED|DOOR)\("?\w+"?\)|"(?:[^"\\]|\\.)*")')


def renamed(text, one):
    """C in which `one` says for each name what stands there instead. A text in quotes stays as it is, and so does what the linker calls something: a program may call things there what it likes."""
    return "".join(x if i % 2 else WORDS.sub(one, x) for i, x in enumerate(KEPT.split(text)))


def like_a_part(name):
    """May a part of a record be called like this in C? Then it would get another name with this piece, so it stays. All of them end like that: see `cid`."""
    return name.endswith("_")


def shape(name, text, names):
    """A piece of C without the names of other pieces in it, as a hash, and these names in the order in which they come."""
    uses = {}
    one = lambda m: "@" if m[0] == name else f"@{uses.setdefault(m[0], len(uses))}" if m[0] in names else m[0]
    same = renamed(text, one)
    if text.startswith(("extern ", "static const ")):       # those have a place of their own
        same = name
    return hashlib.sha256(same.encode()).hexdigest(), list(uses)


def alike(roots, look, rank=lambda n: n):
    """Which of these pieces, and of all that they use, are the same: the name of each that goes away, and of the one that stays. `look(name)` gives the hash of its shape, or None
    if it has to stay, what it uses, in order, and what else has to be equal."""
    what, open_, groups, todo = {}, set(), {}, [(n, False) for n in sorted(roots, reverse=True)]
    while todo:
        n, after = todo.pop()
        if not after and (n in what or n in open_):
            continue
        form, uses, more = look(n)
        if not after:
            open_.add(n)
            todo += [(n, True), *((m, False) for m in reversed(uses))]
            continue
        open_.discard(n)
        circle = any(m in open_ for m in uses)              # what comes back to itself by way of others stays as it is
        what[n] = n if form is None or circle else hashlib.sha256(repr((form, [what[m] for m in uses], more)).encode()).hexdigest()
        groups.setdefault(what[n], []).append(n)
    out = {}
    for group in groups.values():
        first = min(group, key=rank)
        out.update({n: first for n in group if n != first})
    return out


def fold(g, roots, texts):
    """Take away what is there twice, in `g`, for a program that is one C file. `texts` is other C that names it, and comes back with the names that are left."""
    from units import named
    pieces, copies, made = named(g), {g.cname(g.decls[c]) for c in g.copies}, g.reached(roots)
    if not copies & made.keys():
        return texts
    whole = {**pieces, **{n: f"{x['head']} {{{x['text']}" for n, x in made.items()}}
    seen, place = {}, {n: i for i, n in enumerate(whole)}

    def look(n):
        if n not in seen:
            form, uses = shape(n, re.sub(r"\bCALL\(\d+", "CALL(", whole[n]), whole)       # which function is called is only said while `ask` looks for something
            seen[n] = None if n in made and n not in copies or like_a_part(n) else form, uses, None
        return seen[n]
    g.gone = to = alike(made, look, place.get)              # whoever is used comes before whoever uses it
    now = lambda text: renamed(text, lambda m: to.get(m[0], m[0]))
    name = {x: n for n, x in pieces.items()}
    g.types[:] = [f"typedef {to[name[x]]} {name[x]};" if name[x] in to else now(x) for x in g.types]       # whoever goes on in C may use the name
    for part in g.consts, g.externs, g.finals, g.helpers:
        for n, x in list(part.items()):
            part[n] = now(x)
            if part is g.helpers and n in to:
                del part[n]
    for x in made.values():
        x.update(head=now(x["head"]), text=now(x["text"]), calls={to.get(m, m) for m in x["calls"]})
    return [now(x) for x in texts]
