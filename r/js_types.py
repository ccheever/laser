"""What JavaScript has for each type of Laser S, where the parts of it lie in memory, and what TypeScript hears of it. LLP 0068.012.

A type is told to the other side as a word (`u32`, `bool`, `text`), the name of a record or a sum, `{"list": …}`, or `{"array": …, "n": 16}`."""
import re

from generic import any_record
from names import line_in
from program import BITS, REALS, cid, gap, listed, loan, number, say, vec
from syntax import Wrong

ARRAYS = {"u8": "Uint8Array", "u16": "Uint16Array", "u32": "Uint32Array", "u64": "BigUint64Array", "i8": "Int8Array", "i16": "Int16Array", "i32": "Int32Array", "i64": "BigInt64Array", "f32": "Float32Array", "f64": "Float64Array"}
RESERVED = set("break case catch class const continue debugger default delete do else enum export extends false finally for function if import in instanceof new null return super switch this throw true try typeof var void while with yield let static await implements interface package private protected public arguments eval undefined NaN Infinity".split())


class Unheard(Exception):
    """JavaScript has no value for this."""


def safe(n):
    """A name that JavaScript would not take for a word of its own."""
    return n + "$" if n in RESERVED else n                  # nothing in a program can have such a name


def is_text(g, raw):
    return raw == "text" or isinstance(raw, str) and g.decls.get(raw, " ")[0] == "type" and is_text(g, g.decls[raw][3])


def hear(g, raw, at=0):
    """A type as its author wrote it, for the other side."""
    if is_text(g, raw):
        return "text"
    if isinstance(raw, str):
        d = g.decls.get(raw, " ")
        if number(raw) or raw == "bool":
            return raw
        if d[0] == "type":
            return hear(g, d[3], d[1])
        if raw in g.held:                                   # nobody there looks inside
            return raw
        t = g.type(raw, at)
        if not isinstance(t, tuple) or t[0] not in ("struct", "enum") or g.decls[t[1]][0] not in ("struct", "enum"):
            raise Unheard(f"JavaScript has no value for {say(t)}")
        for what, x in told_parts(g, t):
            if held(g, x):
                raise Unheard(f"{what} is a {x}, which JavaScript holds, so it cannot lie in something else")
        return raw
    if raw[0] == "of" or raw[0] == "array" and any_record(g, raw[1]):       # a record for many types, with its types: it goes by the name that it has in C
        return hear(g, g.type(raw, at)[1], at)
    if raw[0] == "or":
        raise Unheard("a value that may be missing can only be given back")
    inner = hear(g, raw[1], at)
    if held(g, inner):
        raise Unheard(f"JavaScript holds each {inner} by itself, because a `pub fn` changes one. So it has no lists of them")
    return {"list": inner} if raw[0] in ("loan", "list") else {"array": inner, "n": g.type(raw, at)[2]}


def held(g, x):
    return isinstance(x, str) and x in g.held


def told_parts(g, t):
    """What is in a record or a sum: a name to say, and what it is."""
    d = g.decls[t[1]]
    if d[0] == "struct":
        return [(f"{t[1]}.{n}", hear(g, x, at)) for n, at, x in d[3] if n != "_"]
    if any(n == "is" for _, fs, _ in d[3] for n, _ in fs):
        raise Unheard(f"`is` says in JavaScript which case of {t[1]} something is, so no part can have that name")
    return [(f"{t[1]}.{k}.{n}", hear(g, x, d[1])) for k, fs, _ in d[3] for n, x in fs]


def even(n, to):
    return (n + to - 1) // to * to


def layout(g, t, ptr=8, around=()):
    """Size, alignment, and where each part lies, by the rules of C. The library checks all of it again when it is compiled. `ptr` is how large an address is, and `around` are the
    records and sums in which this lies. It can't have one of those in it."""
    if number(t) or t == "bool":
        n = 1 if t == "bool" else (BITS.get(t) or REALS[t]) // 8
        return n, n, []
    if g.flat(t):
        return layout(g, g.tag(t))
    if listed(t) or loan(t):
        return even(ptr + (8 if listed(t) else 4), ptr), ptr, []
    if vec(t):                                              # this and an `or` can only be in the record of a function that waits
        return g.size(t), 8, []
    if t[0] == "or":
        size, to, _ = layout(g, t[1], ptr, around) if t[1] else (0, 1, [])
        to = 8 if g.side_by_side(t) else size if vec(t[1]) else 1 if t[1] and g.size(t[1]) else to
        return even(even(4, to) + size, max(4, to)), 8 if vec(t[1]) else max(4, to), []
    tight = g.size(t) is not None
    if t[0] == "array":
        n, to, _ = layout(g, t[1], ptr, around)
        return n * t[2], to, []
    if t in around:
        raise Wrong(g.decls[t[1]][1], f"{say(t)} would contain itself")
    around = (*around, t)
    if t[0] == "struct":
        at, most, rows = 0, 1, []
        for n, x in g.fields(t):
            size, to, _ = layout(g, x, ptr, around)
            at = at if tight else even(at, to)
            rows.append((n, x, at))
            at, most = at + size, max(most, to)
        return (at, g.even(t), rows) if tight else (even(at, most), most, rows)
    rows, large, most = [], 0, 1                            # a sum: which case, and behind that the parts of that case
    for k, fs in g.cases(t):
        at, own, mine = 0, 1, []
        for n, x in fs:
            size, to, _ = layout(g, x, ptr, around)
            at = even(at, to)
            mine.append((n, x, at))
            at, own = at + size, max(own, to)
        rows.append((k, mine))
        large, most = max(large, even(at, own)), max(most, own)
    start = even(4, most)
    return even(start + large, max(4, most)), max(4, most), [(k, [(n, x, at + start) for n, x, at in mine]) for k, mine in rows]


def tables(g, used, ptr):
    """The records and the sums that somebody may ask for, and C that holds the numbers against the compiler's own."""
    records, sums, checks = {}, {}, []

    def add(x):
        if isinstance(x, dict):
            return add(x.get("list") or x.get("array"))
        d = g.decls.get(x, " ")
        if x in records or x in sums or d[0] not in ("struct", "enum"):
            return
        t = g.type(x)
        size, _, rows = layout(g, t, ptr)
        c = g.c(t)
        checks.append(f"_Static_assert(sizeof({c}) == {size}, \"{x}\");")
        if x in g.held:
            records[x] = {"size": size, "held": True}
            return
        if d[0] == "struct":
            raw = {n: y for n, _, y in d[3]}
            parts = [{"name": n, "type": hear(g, raw[n], d[1]), "at": at} for n, _, at in rows if not gap(n)]
            checks.extend(f"_Static_assert(__builtin_offsetof({c}, {cid(n)}) == {at}, \"{x}.{n}\");" for n, _, at in rows)
            records[x] = {"size": size, "fields": parts, "gaps": any(gap(n) for n, _, _ in rows)}
        elif g.flat(t):
            sums[x] = {"cases": [k for k, _, _ in d[3]], "bytes": size}
            return
        else:
            cases = [{"name": k, "parts": [{"name": n, "type": hear(g, y, d[1]), "at": at} for (n, y), (_, _, at) in zip(fs, mine)]} for (k, fs, _), (_, mine) in zip(d[3], rows)]
            checks.extend(f"_Static_assert(__builtin_offsetof({c}, u.{cid(k)}.{cid(n)}) == {at}, \"{x}.{k}.{n}\");" for k, mine in rows for n, _, at in mine)
            sums[x] = {"size": size, "cases": cases}
            parts = [p for k in cases for p in k["parts"]]
        for p in parts:
            add(p["type"])
    for x in used:
        add(x)
    return records, sums, checks


def columns_of(about):
    """The records whose lists may be handed over as columns, each with the kind of array for each field."""
    names = {p["type"]["list"] for f in about["functions"] for p in f["takes"] if p.get("columns")}
    return {n: [(f["name"], ARRAYS.get(f["type"], "Uint8Array")) for f in about["records"][n]["fields"]] for n in sorted(names)}


# TypeScript.
NUMBERS = {**{t: "number" for t in ("u8", "u16", "u32", "i8", "i16", "i32", "f32", "f64")}, "u64": "bigint", "i64": "bigint", "bool": "boolean", "text": "string"}


def kind(t):
    """The kind of typed array that has these."""
    return ARRAYS.get(t) if isinstance(t, str) else None


def exact(t, taken, columns=False):
    """A type for TypeScript. What a function takes may be a bit more than what one gives: an array of numbers will do for a typed one. Then `taken`
    says which records have such a list in them."""
    if isinstance(t, str):
        return f"Given_<{t}>" if taken and t in taken else NUMBERS.get(t, t)
    inner, taken_ = t.get("list") or t.get("array"), taken is not False
    own, one = kind(inner), exact(inner, taken)
    plain = "readonly " * taken_ + (f"[{', '.join([one] * t['n'])}]" if "array" in t and not own and t["n"] <= 8 else f"({one})[]" if " " in one else f"{one}[]")
    if not taken_:
        return own or plain
    return " | ".join([*[own] * bool(own), plain, *["Uint8Array"] * (inner == "bool" and "list" in t), *["string"] * (inner == "u8" and "list" in t), *[f"{inner}Columns"] * columns])


def loose(about):
    """The records and sums with a list of numbers somewhere in them."""
    parts = {n: [f["type"] for f in r.get("fields", [])] for n, r in about["records"].items()}
    parts |= {n: [p["type"] for k in s["cases"] if "size" in s for p in k["parts"]] for n, s in about["sums"].items()}

    def has(t):
        return any(map(has, parts.get(t, []))) if isinstance(t, str) else bool(kind(t.get("list") or t.get("array"))) or has(t.get("list") or t.get("array"))
    return {n for n in parts if has(n)}


GIVEN = """/** What a function takes for a T: a list of numbers in there may be a plain array as well. */
export type Given_<T> = T extends BigUint64Array | BigInt64Array ? T | readonly bigint[]
  : T extends Uint8Array | Uint16Array | Uint32Array | Int8Array | Int16Array | Int32Array | Float32Array | Float64Array ? T | readonly number[]
  : T extends object ? { readonly [K in keyof T]: Given_<T[K]> } : T"""


def lent(p):
    """What may be handed over for a change: only what lies in memory as Laser has it."""
    t = p["type"]
    inner = t.get("list") or t.get("array") if isinstance(t, dict) else t
    return t if isinstance(t, str) else f"{inner}Columns" if p.get("columns") else kind(inner) or "Uint8Array"


def comment(g, at, more=()):
    """What stands in front of a declaration in its own file, for whoever looks at the types."""
    lines, i, out = g.texts[at >> 16].split("\n"), line_in(g, at) - 2, []
    while i >= 0 and lines[i].startswith("//"):
        out.insert(0, lines[i][2:].strip())
        i -= 1
    out = [x.replace("*/", "* /") for x in out if not x.startswith("!")] + list(more)
    return [] if not out else [f"/** {out[0]} */"] if len(out) == 1 else ["/**", *(f" * {x}" for x in out), " */"]


def types(g, name, about, memory):
    """The .d.ts. Its types are wider than ours in one way: any number is a `number`, so whether it fits is asked at the call."""
    L = [f"// What {name} has for JavaScript and TypeScript. `laser.py build` wrote this.", '/// <reference lib="es2020.bigint" />', '/// <reference lib="esnext.disposable" />']
    some = loose(about)
    fields = lambda parts: "; ".join(f"{p['name']}: {exact(p['type'], False)}" for p in parts)
    for n, r in about["records"].items():
        if not r.get("held"):
            L += [*comment(g, g.decls[n][1]), f"export interface {n} {{", *(f"  {f['name']}: {exact(f['type'], False)}" for f in r["fields"]), "}"]
    faults = {f["fails"] for f in about["functions"] if "fails" in f}
    for n, s in about["sums"].items():
        whole = " | ".join(f"'{k}'" for k in s["cases"]) if "size" not in s else " | ".join(f"{{ is: '{k['name']}'{'; ' * bool(k['parts'])}{fields(k['parts'])} }}" for k in s["cases"])
        L += [*comment(g, g.decls[n][1]), f"export type {n} = {whole}"]
    for n in sorted(faults):
        L += [f"/** What a function throws that fails with a {n}. `why` says which one. */", f"export interface {n}Error extends Error {{ name: '{n}'; why: {n} }}"]
    for n, cols in columns_of(about).items():
        L += [f"/** A list of {n} as one array for each field. Both sides use the same memory. */", f"export interface {n}Columns {{ {'; '.join(f'{f}: {a}' for f, a in cols)} }}",
              f"export declare const {n}: {{ columns(n: number): {n}Columns }}"]

    def signature(f, params):
        out = [f"{safe(p['name'])}: {lent(p) if p.get('edit') else exact(p['type'], some, bool(p.get('columns')))}" for p in params]
        if f.get("asks"):
            out.append("js: { " + "; ".join(f"{a['name']}({', '.join(safe(p['name']) + ': ' + exact(p['type'], False) for p in a['takes'])}): {exact(a['gives'], False) if a['gives'] else 'void'}" for a in about["asks"] if a["name"] in f["asks"]) + " }")
        return f"({', '.join(out)}): {exact(f['gives'], False) if f['gives'] else 'void'}"

    def told(f):
        return comment(g, f["at"], [f"@throws {{{f['fails']}Error}}"] if "fails" in f else [])
    for n, r in about["records"].items():
        if r.get("held"):
            L += [*comment(g, g.decls[n][1]), f"export declare class {n} {{", "  /** An empty one. */", "  constructor()"]
            for f in about["functions"]:
                if f.get("of") == n:
                    L += [f"  {x}" for x in [*told(f), f["name"] + signature(f, f["takes"][1:])]]
            L += ["  /** Give its memory back. `using` does that by itself. */", "  end(): void", "  [Symbol.dispose](): void", "}"]
    for f in about["functions"]:
        if "of" not in f:
            n, s = f["name"], signature(f, f["takes"])
            L += told(f) + ([f"export declare function {n}{s}"] if safe(n) == n else [f"declare function {safe(n)}{s}", f"export {{ {safe(n)} as {n} }}"])
    L += [f"// {x['name']} is not here: {x['why']}" for x in about["shut"]]
    if any("Given_<" in x for x in L):
        L.append(GIVEN)
    if memory:
        every = " | ".join(ARRAYS.values())
        L.append(f"""/** Arrays where a function finds them without a copy. In Ibex any array is, and this is only so that one program runs everywhere. */
export declare const memory: {{
  /** An array of zeros. It stays until `free`. */
  array<T extends {every}>(kind: {{ new (n: number): T }}, n: number): T
  /** If the memory has grown, arrays in it have the length 0. This gives the same elements again. Columns do that by themselves. */
  renew<T extends {every}>(xs: T): T
  /** Give an array, or columns, back. Nobody may use them or a part of them after that. */
  free(xs: {every} | object): void
}}""")
    return re.sub(r"\n{3,}", "\n\n", "\n".join(L)) + "\n"
