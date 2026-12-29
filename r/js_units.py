"""A library for JavaScript as several C files, so that a second build compiles only what has changed: units.py says how, and LLP 0068.006 why.

Each door is in the unit of the function that it calls. The main unit has what there is only one of: the blocks of a call, the functions that JavaScript calls by name,
and the calls that go out to it. js.h says which these are."""
from laws import all_of, tables, wanted
from names import AT_ONCE
from units import Parts, TooMuch, compiled, end, named, units


def parts_of(g):
    """What `library` in laws.py does for a program that nobody calls from JavaScript."""
    g.apart, g.marks, g.slow, g.jumps, g.hands, g.own, g.refused = True, False, {} if wanted() else None, True, True, {}, []
    all_of(g)
    if g.errors:
        return None
    for d in g.fns("pub"):
        g.door(d)
    if g.errors:
        return None
    if g.own:
        from own import settle
        settle(g)
    asks = {f"{n}, which JavaScript answers": x for i, n in enumerate(g.asks) if (x := g.stub(i, n))}
    reached = g.reached(sorted({*g.doors, *(g.cname(d) for d in g.alone() if d[0] != "anyfn")}))
    texts = [x["text"] for x in reached.values()]
    once = any("once_(" in t for t in texts)
    walls = {f: x for f, x in g.walls.items() if f in reached}
    shared = {**named(g), **g.walks}
    parts = Parts(g, [], reached, walls, asks, once, shared, copies={g.cname(g.decls[c]) for c in g.copies})
    lists = parts.lists()                                   # only what goes out counts, and `units` asks the same
    parts.more = ['#define AGAIN(p, n) js_again_(p, n)\n#define GIVE_BACK(p) js_free_(p)\n#include "lists.h"'] * lists + ['#include "once.h"'] * once
    deep = any("js_deep_(" in t for t in texts)
    parts.base = "#define JS_DEEP 1\n" * deep + "#define JS_LISTS 1\n" * bool(lists or g.held or g.asks) + '#define SHIP 1\n#include "js.h"'
    return parts


def build_units(tool, parts, first, last, flags, more, d, out, fail=None, **how):
    """Compile and link. `first` is what the main unit says before anything else, and `last` has pieces of C for its end. False if it takes one C file after all."""
    for name, text in last.items():
        parts.finals[name] = text
    parts.texts.update({end(name): text for name, text in parts.finals.items()})

    def dislikes(said):
        raise tool.Mistakes(tool.disliked(said))
    try:
        all_ = units(parts, lambda g: f"{tables(g)}\n{first}")
    except TooMuch:
        return False
    compiled(all_, [*flags, *tool.apart("".join(x["text"] for x in parts.functions.values()))], more, d, out, AT_ONCE[0], fail or dislikes, **how)
    tool.promised(parts.g, all_, out, how=flags if "other" not in how else None)      # Clang for this Mac looks at what becomes WebAssembly, too
    return True
