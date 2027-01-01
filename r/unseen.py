"""Functions that a question doesn't look into. LLP 0068.018.

A function that is only given values, or lists to read, and gives back a value, gives the same for the same. Often that is all that a proof takes: then the prover needn't work out
what it does, and the question stays as small as the function that is asked about, whatever that one calls. So each question also goes without these bodies (`#define UNSEEN`). What is
shown like that is shown, because what we know here is true of every such function."""
import re

from program import cid, listed, loan, word

BODY = re.compile(r"^#ifdef UNSEEN //BODY\n(.*?)\n#else //BODY\n.*?\n#endif //BODY$", re.S | re.M)
MOST = 24                                                   # more numbers than this tell less than the body does


def whole_name(g, t):
    """The C function that has a number for all elements of a piece together. Two pieces that are equal have the same one, and only those."""
    c = g.content(t)
    if "whole_" + c not in g.helpers:
        g.on("id", t)
        f = f"__CPROVER_uninterpreted_whole_{c}"
        g.helpers["whole_" + c] = f"VER {f}(VER v, u64 off, u32 len); static VER whole_{c}({c} v, u64 off, u32 len) {{ return {f}(id_{c}(v), off, len); }}"
    return "whole_" + c


def leaves(g, t, x):
    """The words in a value, as C, and what they are. None if there is more in it than words."""
    if word(t) or t == "bool":
        return [(t, x)]
    if g.flat(t):
        return [("u32", x)]
    if loan(t):
        return [("VER", f"{whole_name(g, t[1])}({x}.v, {x}.off, {x}.len)"), ("u32", f"{x}.len")]
    if not isinstance(t, tuple) or t[0] not in ("struct", "array") or t[0] == "struct" and g.decls[t[1]][0] != "struct":
        return None
    if g.vague(t):                                          # a long array is only a number here, as in pure.py
        return [("VER", f"{g.on('id', t[1])}({x}.v)")]
    parts = [(f, f"{x}.{cid(n)}") for n, f in g.fields(t)] if t[0] == "struct" else [(t[1], f"{x}.a[{i}]") for i in range(min(t[2], MOST + 1))]
    out = []
    for f, y in parts:
        more = leaves(g, f, y)
        if more is None or len(out) + len(more) > MOST:
            return None
        out += more
    return out


def only_words(g, t):
    """Is there nothing in it but numbers that are no floats, and bools?"""
    return word(t) or t == "bool" or g.flat(t) or isinstance(t, tuple) and (
        t[0] == "array" and only_words(g, t[1]) or t[0] == "struct" and g.decls[t[1]][0] == "struct" and all(only_words(g, x) for _, x in g.fields(t)))


def unseen(g, d, name):
    """The C that stands for this function if nobody looks into it, or None."""
    t = g.type(d[4], d[1]) if d[4] is not None else None
    if t is None or loan(t) or listed(t) or g.circle(d[2]) or not g.pure(d):                         # see pure.py: nothing in there may give something else the next time
        return None
    given = []
    for _, n, p in g.params(d):
        more = leaves(g, p, f"p_{n}" if loan(p) or g.small(p) else f"(*p_{n})")
        if more is None:
            return None
        given += more
    if leaves(g, t, "r") is None or not given or len(given) > 2 * MOST:
        return None
    say, c, f = lambda t: "u8" if t == "bool" else t, g.c(t), f"__CPROVER_uninterpreted_{name}"
    return "\n".join([f"{c} {f}({', '.join(say(t) for t, _ in given)});", f"static {g.made[name]['head']} {{ {c} r = {f}({', '.join(x for _, x in given)}); {g.fair(t, 'r')} return r; }}"])


def blind(g, bodies):
    """These C functions, each with the one that takes its place when nobody looks."""
    names, out = g.by_c(), []
    for x in bodies:
        name = re.search(r"static (?:INLINE )?[^(]*?(\w+)\(", x)
        d = names.get(name[1]) if name and x.rstrip().endswith("}") else None
        other = unseen(g, g.decls[d], name[1]) if d else None
        out.append(f"#ifdef UNSEEN //BODY\n{other}\n#else //BODY\n{x}\n#endif //BODY" if other else x)
    return out
