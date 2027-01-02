"""The C behind `ask`: each law as a function that draws what it is given, and the laws that nobody has to write."""
import os
import re
from functools import cache
from pathlib import Path

from body import Body
from fold import fold
from generic import Given, SAID, called_by, leads_to, said, tidiers, twin
from names import KINDS, LEFT, LONG, MANY, MEMORY, NOTES, Name, facts, in_c
from program import bare, loan, named, waits
from syntax import Wrong

HERE = Path(__file__).resolve().parent
ROOM = 300                                                  # elements of an array that a law is given


def owned(g, params, x="p"):
    """The C variables that own what has lists in it, and their types. A loan of trees is a loan of a list of them."""
    return [(f"{x}_{n}", t) if not loan(t) else (f"{x}_all_{n}", ("list", t[1])) for _, n, t in params if g.owns(t[1] if loan(t) else t)]


def draws(g, params):
    """C that gives a law its arguments, and shows them if the law is broken."""
    L, show = [], []
    for mode, n, t in params:
        c = g.c(t)
        if loan(t) and g.owns(t[1]):
            L.append(f"{g.c(('list', t[1]))} p_all_{n} = {g.helper('draw', ('list', t[1]))}(); {c} p_{n} = {{p_all_{n}.p, p_all_{n}.len}};")
        elif loan(t):
            L.append(f"static {g.c(t[1])} all_{n}[{ROOM}] __attribute__((aligned(16))); {c} p_{n} = {{all_{n}, pick_len({ROOM})}}; "
                     f"for (u32 i = 0; i < p_{n}.len; i++) all_{n}[i] = {g.helper('draw', t[1])}();")
        elif g.huge(t):
            L += ["#ifdef PROVE", f"static {c} all_{n}; {c} *p_{n} = &all_{n};", "#else", f"static {c} *all_{n}; {c} *p_{n} = all_{n} = zeros_(all_{n}, sizeof *all_{n});",
                  f"if (showing) printf(\"  {n} is all zeros, but for\\n\");", "#endif", f"{g.helper('fill', t)}(p_{n}, \"{n}\");"]
        else:
            L.append(f"{c} p_{n}{g.evenly(t)} = {g.helper('draw', t)}();")
        if t != "Luck" and not g.huge(t):
            show.append(f"printf(\"  {n} = \"); {g.helper('show', t)}(&p_{n}); printf(\"\\n\");")
    return L + [f"if (showing) {{ {' '.join(show)} }}"] if show else L


def law(g, name, params, body, at):
    if waits(body):
        raise Wrong(at, "a law does not wait, it calls what waits")
    b = Body(g, ("law", at, name, [], None, body))
    b.path[0].names = {n: Name(t, f"(*p_{n})" if g.huge(t) else f"p_{n}", "edit" if t == "Luck" else mode, kind="lent") for mode, n, t in params}
    b.path[0].own = owned(g, params)                        # what it was given is its own
    text = b.whole()
    return "    " + "\n    ".join(draws(g, params)) + "\n" + text, b.calls | tidiers(g, params)


def never_stops(g, d):
    """A `pub` function stops for no input."""
    at = d[1]
    args = [(mode, at, ("name", at, n)) if mode != "read" else ("name", at, n) for mode, n, _ in g.params(d)]
    call, gives = ("call", at, ("name", at, Given(d[2])), args), g.function(d)["gives"]
    does = ("let", at, "_", None, call, [("return", at, None)]) if isinstance(gives, tuple) and gives[0] == "or" else ("do", at, call)      # to fail isn't to stop
    needs = [("if", at, ("un", at, "!", s[2]), [("return", at, None)], []) for s in facts(d[5], "needs")]       # only of its devices: see s_needs
    text, calls = law(g, d[2] + "_never_stops", [("edit" if mode == "shared" else mode, n, t) for mode, n, t in g.params(d)], [*needs, does], at)
    place = lambda n, t: f"p_{n}.p, p_{n}.len * (u64)sizeof *p_{n}.p" if loan(t) else f"p_{n}, sizeof *p_{n}" if g.huge(t) else f"&p_{n}, sizeof p_{n}"
    begins = "".join(f"    has_({place(n, t)});\n" for mode, n, t in g.params(d) if mode == "shared")       # whoever calls it from outside shares these
    return text.replace("    HIT(", begins + "    HIT(", 1) if begins else text, calls


def as_before(g, d, plain=None):
    """This function answers as the one before it did, wherever that one answered. Or a fast body as its `plain` one."""
    name, params, made = d[2], g.params(d), g.function(d)
    gives = made["gives"]
    if not plain:
        before = twin(g, name)
        g.old.function(before)
    was = g.cname(plain) if plain else g.old.cname(before)
    if plain:
        g.function(plain)
    L, sides, after = draws(g, params), {"a": [], "b": []}, []
    for mode, n, t in params:
        if g.huge(t):
            raise Wrong(d[1], f"{n} is too large to have it twice, so write a law about {name} that says what it does there")
        if mode != "read":
            for x in "ab":
                if loan(t) and g.owns(t[1]):
                    L.append(f"{g.c(('list', t[1]))} {x}_all_{n} = {g.helper('copy', ('list', t[1]))}(&p_all_{n}, {d[1] | MEMORY << 24}); {g.c(t)} {x}_{n} = {{{x}_all_{n}.p, {x}_all_{n}.len}};")
                    sides[x].append(f"{x}_{n}")
                    continue
                L.append(f"static {g.c(t[1])} {x}_all_{n}[{ROOM}] __attribute__((aligned(16))); memcpy({x}_all_{n}, all_{n}, sizeof all_{n}); {g.c(t)} {x}_{n} = {{{x}_all_{n}, p_{n}.len}};"
                         if loan(t) else f"{g.c(t)} {x}_{n} = {g.helper('copy', t)}(&p_{n}, {d[1] | MEMORY << 24});" if g.owns(t) else f"{g.c(t)} {x}_{n}{g.evenly(t)} = p_{n};")
                sides[x].append(f"{x}_{n}" if loan(t) else f"&{x}_{n}")
            after.append((n, t))
        else:
            for x in "ab":
                sides[x].append(f"p_{n}" if g.small(t) else f"&p_{n}")
    call = lambda f, x: (f"{g.c(gives)} {x}_result = " if gives else "") + f"{f}({', '.join(sides[x])});"
    L += ["era = 1; SAME_LUCK(0);", call(was, "a"), "era = 0; SAME_LUCK(1);", call(g.cname(d), "b")]
    for n, t in ([("result", gives)] if gives else []) + after:
        show = g.helper("show", t)
        L.append(f"if (!{g.helper('alike', t)}(&a_{n}, &b_{n})) {{ if (showing) {{ printf(\"  {n}: \"); {show}(&a_{n}); printf(\" {'plain' if plain else 'before'}, \"); {show}(&b_{n}); "
                 f"printf(\" {'fast' if plain else 'now'}\\n\"); }} stops({d[1] | 1 << 24}); }}")
    ends = [y for x in "ab" for y in owned(g, [("", "result", gives)] * bool(gives) + [p for p in params if p[0] != "read"], x)]
    L += [f"{g.helper('drop', t)}(&{c});" for c, t in ends + owned(g, params)]
    return "    " + "\n    ".join(L), {g.cname(d), was} | tidiers(g, params)


def all_of(g):
    """Look at everything, so that whoever asks hears of every mistake and not only of those on the way."""
    for d in g.fns("type", "struct", "enum", "const"):
        try:
            g.declared(d)
        except Wrong as e:
            g.errors.append(e)
    for d in g.fns("fn", "pub"):
        if not g.function(d).get("wrong") and d[0] == "pub" and not waits(d[5]) and g.has_door(d):
            try:
                g.door(d)
            except Wrong as e:
                g.errors.append(e)
    for n in g.fast:
        if n + "_fast" in g.decls and leads_to(g, n + "_fast") & {n, n + "_fast"}:
            g.errors.append(Wrong(g.fast[n][1], f"the fast body of {n} cannot call {n}"))
    g.names_over()


def look_at_all(g):
    """Also at the laws, which may be the only ones that use something for a type."""
    for d in g.fns("law"):
        try:
            law(g, d[2], g.params(d), d[5], d[1])
        except Wrong as e:
            g.errors.append(e)
    all_of(g)


def whole(g, only=()):
    """All the laws of a program that are asked for: name, C text, and what they call."""
    out = []
    wanted = lambda n: not only or n in only
    if any(n.endswith("_as_before") and g.decls.get(n[:-len("_as_before")], " ")[0] not in ("fn", "pub") for n in only):
        look_at_all(g)                                      # a copy may be there only because a law uses it
    for d in g.fns("law"):
        if wanted(d[2]):
            try:
                out.append((d[2], *law(g, d[2], g.params(d), d[5], d[1])))
            except Wrong as e:
                g.errors.append(e)
    all_of(g)
    for n in g.fast:
        if wanted(n + "_fast_as_plain") and n + "_fast" in g.decls:
            try:
                out.append((n + "_fast_as_plain", *as_before(g, g.decls[n + "_fast"], g.decls[n])))
            except Wrong as e:
                g.errors.append(e)
    for d in g.fns("fn", "pub"):
        if waits(d[5]):
            continue
        before = g.old and twin(g, d[2])
        types = {n for n in named([*(t for _, _, t in d[3]), d[4]]) if n in g.decls}
        # Whoever calls one that has changed is only asked about by name: if that one answers as before, so do they.
        mine = (named_ := any(n + "_as_before" in only for n in called_by(g, d[2]))) or not only and g.old and (g.changed(d[2], calls=False) or before and before[2] != d[2])
        if before and mine:
            if bare(d[3:5]) == bare(before[3:5]) and not any(g.changed(t) for t in types):
                SAID[d[2] + "_as_before"] = said(d[2]) + "_as_before"
                out.append((d[2] + "_as_before", *as_before(g, d)))
            else:
                g.skipped.append(d[2])
        elif g.old and named_:
            g.fresh.append(d[2])
        if d[0] == "pub" and g.has_door(d) and wanted(d[2] + "_never_stops"):
            out.append((d[2] + "_never_stops", *never_stops(g, d)))
    return out


def tables(g):
    files = ['\\1" "' * (k != first) + in_c(f) for k, (f, first) in enumerate(zip(g.files, g.first))]      # see PLACE_OF in rt.h
    text = lambda L: "{" + ", ".join(f'"{x}"' for x in L) + "}"
    told = KINDS if g.lists() or g.adds or g.fns("pub", "extern", "enum") else KINDS[:MEMORY]
    long = "#define LONG 1\n" * (sorted(g.first) != list(range(len(g.first))))
    doors = [(d[1], d[2], [n for mode, n, t in g.params(d) if g.lies(mode, t)][:8]) for d in g.fns("pub")]
    doors = [f'{{{at}, "{name}", {text(has)}}}' for at, name, has in doors if has]
    long += f"#define DOORS {', '.join(doors)}\n" * bool(doors)
    return f"{long}static const char *const kinds[] = {text(told)}, *const files[] = {text(files or ['?'])};"


def source(g, laws):
    """The C that looks for an answer. The numbers in the text are good guesses for what a law is given."""
    texts = [re.sub(r"""//.*|"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])+'""", " ", t).replace("_", "") for t in g.texts]
    numbers = {int(x, 16 if x[:2] == "0x" else 10) for t in texts for x in re.findall(r"\b(?:0x[\da-fA-F]+|\d+)\b", t)}
    numbers = sorted(n for n in numbers if n < 1 << 64) or [0]
    reals = sorted({x for t in texts for x in re.findall(r"(?<![\w.])\d+(?:\.\d+(?:[eE][+-]?\d+)?|[eE][+-]?\d+)(?!\w)", t)})[:200]
    bodies = g.bodies(sorted(set(g.tidies.values()).union(*(calls for _, _, calls in laws)))) + (g.old.bodies(sorted({c for _, _, calls in laws for c in calls})) if g.old else [])
    return "\n".join([
        f"#define BLOCKS {max(1, len(g.spots))}", *([f"#define REALS {', '.join(reals)}"] if reals else []), *([f"#define PLANTED {len(g.planted)}"] if g.planted else []),
        *(["#define JUNK"] if any("UNSET(" in b for b in [*bodies, *(text for _, text, _ in laws)]) else []), tables(g), f'#include "{HERE}/rt.h"', *[f'#include "{HERE}/lists.h"'] * g.lists(), *g.types, *g.consts.values(), *g.helpers.values(), *g.externs.values(), *bodies,
        *(f"static void law_{n}(void) {{\n{'    others_ = 0;' * any('has_(' in x for x in [*bodies, *(x for _, x, _ in laws)])}{text}\n}}" for n, text, _ in laws),
        f"enum {{ WORDS = {len(numbers)}, SLOW = {LONG}, MANY = {MANY}{f', LEFT = {LEFT}' * g.lists()} }};",
        f"static const char *const names[] = {{{', '.join(f'{chr(34)}{said(n)}{chr(34)}' for n in g.names) or '0'}}};",
        f"static const int spots[] = {{{', '.join(map(str, g.spots)) or '0'}}};",
        f"static const u64 words[] = {{{', '.join(f'{n}ull' for n in numbers)}}};",
        "static const struct { const char *name; void (*run)(void); int more; } laws[] = {" + ", ".join(f'{{"{n}", law_{n}, {int(differs(g, text, calls))}}}' for n, text, calls in laws) + "};",
        f'#ifndef PROVE\n#include "{HERE}/runner.h"\n#endif\n'])


@cache
def type_named(x):
    """Which type this C declares. To look for that at the end of each text takes long, and a program has the same ones for each of its functions."""
    return re.search(r"(\w+)( __attribute__\(\(vector_size\(\d+\)\)\))?;(\n#endif)?$", x).group(1)


def types_of(g):
    return {type_named(x): x for x in g.types}


def needed(parts, text):
    """The names of all parts that this text leads to."""
    need, todo = set(), re.findall(r"\w+", text)
    while todo:
        w = todo.pop()
        if w in parts and w not in need:
            need.add(w)
            todo += re.findall(r"\w+", parts[w])
    return need


def alone(g, name, text, calls):
    """One law with no more than it leads to. The prover gets this, and its answer is kept for this, so a change elsewhere doesn't ask again."""
    parts = {**types_of(g), **g.consts, **g.helpers, **g.externs}
    fns = {n: x["head"] + x["text"] for n, x in g.made.items() if "text" in x and n not in g.externs}
    need = needed({**parts, **fns}, " ".join([text, *calls]))
    bodies = g.bodies(sorted(need & fns.keys()))
    c = "\n".join(["#define BLOCKS 1", *["#define JUNK"] * any("UNSET(" in x for x in [text, *bodies]), tables(g), f'#include "{HERE}/rt.h"', *[f'#include "{HERE}/lists.h"'] * g.lists(),
                   *(x for n, x in parts.items() if n in need), *bodies, f"static void law_{name}(void) {{\n{text}\n}}\n"])
    return re.sub(r"\b(HIT\(\d+\)|CALL\(\d+, \d+\)|BACK\(\));", "", c)      # which say something only in a run


def differs(g, text, calls):
    """Could this law give something else the next time, though it is given the same? Then no number of runs is all there are."""
    from bounded import outside
    out, todo = set(), set(calls)
    while todo:
        n = todo.pop()
        out.add(n)
        todo |= set(g.made.get(n, {}).get("calls", ())) - out
    return bool(outside(g, calls)) or any(re.search(r"\b(?:unique_|secret_u64)\(", x) for x in (text, *(g.made.get(n, {}).get("text", "") for n in out)))


def wanted():
    """Whether loops do many turns at a time where they can. Somebody who measures may want them as they were written."""
    return os.environ.get("LASER_TURNS") != "1" and not NOTES[0]        # many turns at a time say nothing


def library(g, start=None, marks=False, quick=None, scene=None, jumps=True, apart=False):
    """Plain C with every check left in. Only `pub` functions can be seen from outside. `start` is what `run` calls, and then a door that is only for JavaScript is a function like any other. With
    `quick`, or if nobody says, loops do many turns at a time where they can: see own.py. `scene` is a law for `time`. With `apart` it is a list of C files, or what else `apart` makes of the parts: see units.py."""
    g.apart, g.marks, g.slow, g.jumps, g.hands, g.own, g.refused = bool(apart), marks, {} if (wanted() if quick is None else quick) else None, jumps, True, {}, []
    for n in g.copies if apart else ():                     # what a proof asked for was written before anybody knew that this is for several files
        if not g.made.get(m := g.cname(g.decls[n]), {"wrong": True}).get("wrong"):
            del g.made[m]
    all_of(g)
    doors = g.fns("pub")
    if g.errors:
        return ""
    walls = [g.door(d) for d in doors if not waits(d[5]) and (start is None or g.has_door(d))]
    alone = [g.cname(d) for d in g.alone() if d[0] == "fn"]
    alone += [g.cname(g.decls[n]) for n in g.raw if g.real and n in g.decls]
    roots = list(dict.fromkeys([*([g.cname(d) for d in [*doors, *(start or ())]] or [g.cname(d) for d in g.fns("fn") if d[2] not in g.copies and not g.only_said(d)]), *alone]))
    text, calls = law(g, scene[2], g.params(scene), scene[5], scene[1]) if scene else ("", [])
    if g.own:
        from own import settle
        settle(g)
    if g.copies and not (apart or start or scene or marks):     # those who ask by name find each of them
        walls = fold(g, sorted({*getattr(g, "doors", ()), *alone}) if getattr(g, "doors", ()) else roots, walls)      # JavaScript has several doors for one function
    if apart:
        from units import Parts, named, units
        write = units if apart is True else apart
        reached = g.reached(roots)
        texts = [x["text"] for x in reached.values()]
        more = [f'#include "{h}"' for h, there in (("blocks.h", g.shown), ("lists.h", True), ("once.h", any("once_(" in t for t in texts))) if there]
        return write(Parts(g, more, reached, {g.cname(d): w for d, w in zip([d for d in doors if not waits(d[5])], walls)}, g.finals, any("once.h" in x for x in more), named(g), copies={g.cname(g.decls[c]) for c in g.copies}), tables)
    bodies = g.bodies(roots + sorted(calls), True)
    parts = {**types_of(g), **g.consts, **g.helpers, **g.externs}
    if g.only_ships():                                      # also nothing that only a plain body or a fact would need
        need = needed(parts, " ".join([*roots, *bodies, *walls, *g.finals.values()]))
        parts, g.grows = {n: x for n, x in parts.items() if n in need}, any(n.startswith("G_") for n in need)
    once = any("once_(" in b for b in [*bodies, text])
    more = [f'#include "{HERE}/blocks.h"'] * bool(g.shown) + [f'#include "{HERE}/lists.h"'] * g.lists() + [f'#include "{HERE}/once.h"'] * once
    if scene:
        more, walls = [f'#include "{HERE}/clock.h"', *more], [*walls, f"static void scene_(void) {{\n{text}\n}}"]
    return "\n".join([tables(g), *["#define TIME"] * bool(scene), *["#define ONCE"] * once, *["#define LOOKED , used"] * bool(g.looked()), f'#define SHIP 1\n#include "{HERE}/rt.h"', *more, *parts.values(), *bodies, *g.finals.values(), *walls]) + "\n"
