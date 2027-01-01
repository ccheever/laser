"""The JavaScript for each function of a library: a module for Node, Bun and browsers with the WebAssembly in it, and a small one for Ibex, where
`one/js/bridge` does the work. LLP 0068.012.

Each function gets code of its own that knows its types, because one that asks for each value what it is takes several times as long. All of it
lies inside of one function, and what a program calls its things is only seen outside of that and as names of fields."""
import base64
import json
import re

from js_types import ARRAYS, RESERVED, columns_of, safe
from names import all_or_none
from program import number, word

SIZE = {"u8": 1, "u16": 2, "u32": 4, "u64": 8, "i8": 1, "i16": 2, "i32": 4, "i64": 8, "f32": 4, "f64": 8, "bool": 1}
CALLS = {"u8": "Uint8", "u16": "Uint16", "u32": "Uint32", "u64": "BigUint64", "i8": "Int8", "i16": "Int16", "i32": "Int32", "i64": "BigInt64", "f32": "Float32", "f64": "Float64"}
# What JavaScript says of a value that does not fit, and the test for that. The bridge has the same words.
WANTED = {"u8": "a whole number from 0 to 255", "u16": "a whole number from 0 to 65535", "u32": "a whole number from 0 to 4294967295", "i8": "a whole number from -128 to 127",
          "i16": "a whole number from -32768 to 32767", "i32": "a whole number from -2147483648 to 2147483647", "u64": "a bigint from 0 to 2n ** 64n - 1n",
          "i64": "a bigint from -(2n ** 63n) to 2n ** 63n - 1n", "f32": "a number", "f64": "a number", "bool": "true or false", "text": "a string"}
WHOLE = {"u8": "({x} & 255) !== {x}", "u16": "({x} & 65535) !== {x}", "u32": "{x} >>> 0 !== {x}", "i8": "{x} << 24 >> 24 !== {x}", "i16": "{x} << 16 >> 16 !== {x}", "i32": "({x} | 0) !== {x}"}


def key(name):
    """A field in an object that is written down. `__proto__: x` would say what the object inherits from."""
    return f"[{q(name)}]" if name == "__proto__" else name


def plain(t):
    """Is this a word, or true or false?"""
    return isinstance(t, str) and t in SIZE


def array(t, but=None):
    """The kind of typed array for elements of this type."""
    return ARRAYS.get(t, "Uint8Array" if t == "bool" and but else None) if isinstance(t, str) else None


def wrong(t, x):
    if t in WHOLE:
        return f"typeof {x} !== 'number' || {WHOLE[t].format(x=x)} || is({x}, -0)"
    if t in ("u64", "i64"):
        return f"typeof {x} !== 'bigint' || BigInt.as{'Uint' if t == 'u64' else 'Int'}N(64, {x}) !== {x}"
    return f"typeof {x} !== '{'boolean' if t == 'bool' else 'number'}'"


def q(x):
    return json.dumps(x, ensure_ascii=False)


def field(o, n):
    return f"{o}.{n}"


def one_of(names):
    said = [f"'{k}'" for k in names]
    return said[0] if len(said) == 1 else f"{', '.join(said[:-1])} or {said[-1]}"


def code(t):
    """A name for a type that can be part of a name."""
    return t if isinstance(t, str) else f"L${code(t['list'])}" if "list" in t else f"A{t['n']}${code(t['array'])}"       # no name in a program has a $


class Glue:
    """Writes the functions that a library needs, each once."""

    def __init__(self, about):
        self.about, self.records, self.sums = about, about["records"], about["sums"]
        self.done = {}
        self.columns = columns_of(about)

    def need(self, name, text):
        if name not in self.done:
            with all_or_none(self.done):
                self.done[name] = ""
                self.done[name] = text()
                self.done[name] = self.done.pop(name)
        return name

    def size(self, t):
        """How many bytes something has. A list has where it lies, how long it is, and how much room."""
        if isinstance(t, dict):
            return 12 if "list" in t else self.size(t["array"]) * t["n"]
        return SIZE.get(t) or (12 if t == "text" else self.records[t]["size"] if t in self.records else self.sums[t].get("size") or self.sums[t]["bytes"])

    def flat(self, t):
        return isinstance(t, str) and t in self.sums and "size" not in self.sums[t]

    def is_held(self, t):
        return isinstance(t, str) and bool(self.records.get(t, {}).get("held"))

    # Values that go in.
    def put(self, t, v, at, path="''"):
        """Statements that write the value `v` at an address, or throw. The value first: a getter may make the memory larger, and then `dv` is another one."""
        if plain(t):
            return f"const x = {v}; if ({wrong(t, 'x')}) no(x, {q(WANTED[t])}, {path}); " + (f"dv.setUint8({at}, x ? 1 : 0)" if t == "bool" else f"dv.set{CALLS[t]}({at}, x, true)")
        if self.flat(t):
            return f"const x = {self.index(t)}({v}, {path}); dv.setUint{8 * self.size(t)}({at}, x, true)"
        inner = f"{self.writer(t)}({v}, {at})" if t != "text" and (isinstance(t, str) or "array" in t) else \
            f"const p = {self.many(t)}({v}); dv.setUint32({at}, p, true), dv.setUint32({at} + 4, N, true), dv.setUint32({at} + 8, 0, true)"
        return inner if path == "''" else f"try {{ {inner} }} catch (e) {{ throw within(e, {path}) }}"

    def index(self, t):
        """Which case of a sum without parts a string says."""
        names = self.sums[t]["cases"]
        return self.need(f"index_{t}", lambda: f"function index_{t}(v, path) {{ switch (v) {{ {' '.join(f'case {q(k)}: return {i};' for i, k in enumerate(names))} }} no(v, {q(one_of(names))}, path) }}")

    def writer(self, t):
        """A function that writes a record, a sum or an array."""
        name = f"put_{code(t)}"
        if isinstance(t, dict):
            one, n = t["array"], t["n"]
            wanted = f"{f'a {array(one)} or ' if array(one) else ''}an array with {n} elements"
            quick = f"if (kindOf(v) === '{array(one)}') {{ v = still(v); if (lengthOf(v) === {n}) return void u8.set(new Uint8Array(bufferOf(v), startOf(v), {n * SIZE[one]}), at) }}\n  " if array(one) else ""
            return self.need(name, lambda: f"function {name}(v, at) {{\n  {quick}if (!isArray(v) || v.length !== {n}) no(v, {q(wanted)})\n  let i = 0\n  try {{ for (; i < {n}; i++) {{ {self.put(one, 'v[i]', f'at + i * {self.size(one)}')} }} }} catch (e) {{ throw within(e, `[${{i}}]`) }}\n}}")
        if t in self.records:
            r = self.records[t]
            lines = lambda: "".join(f"  {{ {self.put(f['type'], field('v', f['name']), f'''at + {f['at']}''', q('.' + f['name']))} }}\n" for f in r["fields"])
            clean = f"  u8.fill(0, at, at + {r['size']})\n" * r["gaps"]
            return self.need(name, lambda: f"function {name}(v, at) {{\n  if (typeof v !== 'object' || v === null) no(v, {q('an object, a ' + t)})\n{clean}{lines()}}}")
        cases = self.sums[t]["cases"]

        def text():
            rows = [f"    case {q(k['name'])}: {{ dv.setUint32(at, {i}, true); {' '.join('{ ' + self.put(p['type'], field('v', p['name']), f'''at + {p['at']}''', q('.' + p['name'])) + ' }' for p in k['parts'])} return }}\n" for i, k in enumerate(cases)]
            return f"function {name}(v, at) {{\n  if (typeof v !== 'object' || v === null) no(v, {q('an object, a ' + t)})\n  switch (v.is) {{\n{''.join(rows)}  }}\n  no(v.is, {q(one_of([k['name'] for k in cases]))}, '.is')\n}}"
        return self.need(name, text)

    def many(self, t):
        """A function that copies a list and gives its address, with the length in N."""
        if t == "text":
            return "text"
        one = t["list"]
        name, size = f"list_{code(one)}", self.size(one)
        kind = array(one, True)

        def text():
            wanted = self.wanted(t)
            head = "  if (typeof v === 'string') return text(v)\n" * (one == "u8")
            tail = f"  no(v, {q(wanted)})" if not kind else f"  return copied(v, '{kind}', {size}, {q(wanted)})" if one != "bool" else f"  const at = copied(v, '{kind}', 1, {q(wanted)})\n  bools(at, N)\n  return at"
            return (f"function {name}(v) {{\n{head}  if (isArray(v)) {{\n    const n = v.length, at = many(v, n, {size})\n    let i = 0\n"
                    f"    try {{ for (; i < n; i++) {{ {self.put(one, 'v[i]', f'at + i * {size}')} }} }} catch (e) {{ throw within(e, `[${{i}}]`) }}\n    N = n\n    return at\n  }}\n{tail}\n}}")
        return self.need(name, text)

    def wanted(self, t, columns=False):
        one = t["list"]
        name = isinstance(one, str) and {"u8": "whole numbers", "bool": "booleans", "text": "strings"}.get(one) or (("bigints" if one in ("u64", "i64") else "numbers" if number(one) else one) if isinstance(one, str) else "arrays")
        return f"an array of {name}" + (f", or a {array(one)}" if array(one) else ", or a Uint8Array" if one == "bool" else "") + " or a string" * (one == "u8") + f", or columns of {one}" * columns

    # Values that come out.
    def get(self, t, at):
        if t == "bool":
            return f"dv.getUint8({at}) !== 0"
        if plain(t):
            return f"dv.get{CALLS[t]}({at}, true)"
        if t == "text":
            return f"string(dv.getUint32({at}, true), dv.getUint32({at} + 4, true))"
        return f"{self.reader(t)}({at})"

    def reader(self, t):
        name = f"get_{code(t)}"
        literal = lambda parts, at="at": ", ".join(f"{key(p['name'])}: {self.get(p['type'], f'''{at} + {p['at']}''')}" for p in parts)
        if isinstance(t, dict):
            one = t.get("list") or t["array"]
            size, head = self.size(one), "const p = dv.getUint32(at, true), n = dv.getUint32(at + 4, true)" if "list" in t else f"const p = at, n = {t['n']}"
            if array(one):
                return self.need(name, lambda: f"function {name}(at) {{ {head}; return new {array(one)}(heap.buffer.slice(p, p + n * {size})) }}")
            return self.need(name, lambda: f"function {name}(at) {{\n  {head}, xs = []\n  for (let i = 0, from = p; i < n; i++, from += {size}) xs.push({self.get(one, 'from')})\n  return xs\n}}")
        if t in self.records:
            return self.need(name, lambda: f"function {name}(at) {{ return {{ {literal(self.records[t]['fields'])} }} }}")
        s = self.sums[t]
        if "size" not in s:
            return self.need(name, lambda: f"const {name}$s = [{', '.join(map(q, s['cases']))}]\nfunction {name}(at) {{ return {name}$s[dv.getUint{8 * self.size(t)}(at, true)] }}")
        rows = lambda: "".join(f"    case {i}: return {{ is: {q(k['name'])}{', ' * bool(k['parts'])}{literal(k['parts'])} }}\n" for i, k in enumerate(s["cases"]))
        return self.need(name, lambda: f"function {name}(at) {{\n  switch (dv.getUint32(at, true)) {{\n{rows()}  }}\n}}")

    # Columns.
    def table(self, name):
        """How columns of this record become a table of addresses, and flat records and back, when a function cannot use them as they lie."""
        cols, r = self.columns[name], self.records[name]
        types = {f["name"]: f["type"] for f in r["fields"]}
        lines, rows, back = [], [], []
        for i, (n, T) in enumerate(cols):
            size = SIZE[types[n]]
            if i:
                length = f"if (N !== n) throw new No(`expected ${{n}} elements, as in {cols[0][0]}, found ${{N}}`, '')"
            else:
                length = "n = N"
            lines.append(f"  try {{ const x = {field('v', n)}; let p = copy ? -1 : here(x, '{T}'); if (p < 0) {{ if (edit) lent(x, '{T}', {q('a ' + T)}); p = copied(x, '{T}', {size}, {q('a ' + T)}); if (edit) edit.push(x, '{T}', p, P) }} {length}; dv.setUint32(to + {4 * i}, p, true) }} catch (e) {{ throw within(e, {q('.' + n)}) }}\n")
            at = next(f["at"] for f in r["fields"] if f["name"] == n)
            call, t = ("Uint8", "") if types[n] == "bool" else (CALLS[types[n]], ", true")
            one = f"dv.getUint32(from + {4 * i}, true) + i * {size}"
            rows.append(f"dv.set{call}(at + i * {r['size']} + {at}, dv.get{call}({one}{t}){t});")
            back.append(f"dv.set{call}({one}, dv.get{call}(at + i * {r['size']} + {at}{t}){t});")
        self.need(f"cols_{name}", lambda: f"function cols_{name}(v, edit, copy) {{\n  const t = tableAt(v, {q(name)}); if (t >= 0 && !copy) return t\n  const to = room({4 * len(cols)})\n  let n = 0\n{''.join(lines)}  N = n\n  return to\n}}")
        clean = f"  u8.fill(0, at, at + n * {r['size']})\n" * r["gaps"]
        self.need(f"flat_{name}", lambda: f"function flat_{name}(from, n) {{\n  const at = room(n * {r['size']})\n{clean}  for (let i = 0; i < n; i++) {{ {' '.join(rows)} }}\n  return at\n}}\nfunction unflat_{name}(at, from, n) {{ for (let i = 0; i < n; i++) {{ {' '.join(back)} }} }}")
        return name

    def odd_table(self, name, t, n):
        """In columns only a `bool` can be wrong, because JavaScript sees it as a byte."""
        types = {f["name"]: f["type"] for f in self.records[name]["fields"]}
        return "".join(f"try {{ bools(dv.getUint32({t} + {4 * i}, true), {n}) }} catch (e) {{ throw within(e, {q('.' + c)}) }} " for i, (c, _) in enumerate(self.columns[name]) if types[c] == "bool")

    # Functions.
    def callable(self, f, nested):
        """The body of one function for JavaScript. Its arguments are called a0, a1 and so on."""
        takes, copy = f["takes"], "asks" in f                # while JavaScript runs in the middle, it could change what it has lent, so then all is copied
        given = [f"a{i}" for i in range(len(takes))] + ["js"] * copy
        self_of = f.get("of")
        early, first, then, last, args, back, use = [], [], [], [], [], [], []      # `early` is what a `finally` can see too, and `last` comes when no getter runs any more
        lists = [i for i, p in enumerate(takes) if p["type"] == "text" or isinstance(p["type"], dict) and "list" in p["type"]]
        edits = [i for i in lists if takes[i].get("edit")] + [i for i, p in enumerate(takes) if p.get("edit") and isinstance(p["type"], dict) and "array" in p["type"]]
        cols = [i for i, p in enumerate(takes) if p.get("columns")]
        lies, room, held = {}, False, [i for i, p in enumerate(takes) if isinstance(p["type"], str) and self.records.get(p["type"], {}).get("held")]
        for i in cols:                                      # read once, because the next time a getter may give something else
            first.append(f"now = {q(takes[i]['name'])}; a{i} = columnsOf(a{i}, [{', '.join(q(n) for n, _ in self.columns[takes[i]['type']['list']])}], {q('' if copy else takes[i]['type']['list'])})")
        if edits:
            those = [i for i in range(len(takes)) if i in lists or i in edits or isinstance(takes[i]["type"], dict)]
            if len(those) > 1 or cols:
                lies = {i: f"{f'if (!tableIn(a{i})) ' * (len(those) == 1)}lies(where_, {i}, {q(takes[i]['name'])}, a{i}, {'true' if i in edits else 'false'}); " for i in those}      # columns of ours do not meet
                early.append("const where_ = []")
                last.append(f"now = {q(takes[edits[-1]]['name'])}; apart(where_)")
        for i, p in enumerate(takes):
            t, a, name = p["type"], f"a{i}", q(p["name"])
            edit, lie = bool(p.get("edit")), lies.get(i, "")
            lie_here = f"; if (p{i} >= 0) {lie[:-2]}" * bool(lie)
            if i in held:
                continue
            if i in cols:
                room = True
                n = self.table(t["list"])
                early.append(f"let p{i} = 0, n{i} = 0, t{i} = 0{f', e{i}' if edit else ''}")
                flat = f"no({a}, {q('columns of ' + n)})" if edit else f"{{ if (!isArray({a})) no({a}, {q(self.wanted(t, True))}); p{i} = {self.many(t)}({a}), n{i} = N }}"
                then.append(f"now = {name}; {lie}if (isColumns({a})) {{ t{i} = cols_{n}({a}, {f'e{i} = []' if edit else 'null'}, {'true' if copy else 'false'}); n{i} = N }} else {flat}")
                if odd := self.odd_table(n, f"t{i}", f"n{i}"):
                    last.append(f"now = {name}; if (t{i}) {{ {odd}}}")
                if edit:
                    back.append(f"if (e{i} && ran) {{ if (p{i}) unflat_{n}(p{i}, t{i}, n{i}); for (let i = 0; i < e{i}.length; i += 4) back(e{i}[i], e{i}[i + 1], e{i}[i + 2], n{i}, e{i}[i + 3], gave_) }}")
                args += [f"p{i}", f"n{i}"]
            elif i in lists:
                one = "u8" if t == "text" else t["list"]
                kind = array(one, True)
                room = True
                if kind and t != "text" and not copy:
                    early.append(f"let p{i} = here({a}, '{kind}'), n{i} = N{f', c{i} = null' if edit else ''}{f', h{i} = p{i} >= 0' if one == 'bool' and not edit else ''}{lie_here}")
                    take = f"{self.many(t)}({a})"
                    if edit:
                        take = f"(lent({a}, '{kind}', {q(self.lent(p))}), copied({a}, '{kind}', {self.size(one)}, {q(self.lent(p))}))"
                    then.append(f"if (p{i} < 0) {{ now = {name}; {lie}p{i} = {take}, n{i} = N{f', c{i} = P' if edit else ''} }}")
                    if one == "bool":                       # a copy that may not change was looked at when it was made
                        last.append(f"now = {name}; {'' if edit else f'if (h{i}) '}bools(p{i}, n{i})")
                    if edit:
                        back.append(f"if (c{i} !== null && ran) back({a}, '{kind}', p{i}, n{i}, c{i}, gave_)")
                else:
                    edit_ = f"lent({a}, '{kind}', {q(self.lent(p))}); " if edit else ""
                    early.append(f"let p{i} = 0, n{i} = 0{f', c{i}' if edit else ''}")
                    then.append(f"now = {name}; {edit_}{lie}p{i} = {self.many(t)}({a}), n{i} = N{f', c{i} = P' if edit else ''}")
                    if edit:
                        back.append(f"if (ran) back({a}, '{kind}', p{i}, n{i}, c{i}, gave_)")
                args += [f"p{i}", f"n{i}"]
            elif plain(t):
                then.append(f"now = {name}; if ({wrong(t, a)}) no({a}, {q(WANTED[t])})")
                args.append(a)
            elif self.flat(t):
                then.append(f"now = {name}; const p{i} = {self.index(t)}({a}, '')")
                args.append(f"p{i}")
            elif edit:                                      # an array of a length that is known
                room, kind, n = True, array(t["array"], True), t["n"]
                size, wanted = self.size(t["array"]), q(self.lent(p))
                early.append(f"let p{i} = {-1 if copy else f'''here({a}, '{kind}'), n{i} = N'''}, c{i} = null{lie_here}")
                last += [f"now = {name}; bools(p{i}, {n})"] * (t["array"] == "bool")
                then.append(f"now = {name}; if (p{i} < 0) {{ {a} = still({a}); if (kindOf({a}) !== '{kind}' || lengthOf({a}) !== {n}) no({a}, {wanted}); lent({a}, '{kind}', {wanted}); {lie}p{i} = copied({a}, '{kind}', {size}, {wanted}), c{i} = P }}"
                            + ("" if copy else f" else if (n{i} !== {n}) no({a}, {wanted})"))
                back.append(f"if (c{i} !== null && ran) back({a}, '{kind}', p{i}, {n}, c{i}, gave_)")
                args.append(f"p{i}")
            else:                                           # a record, a sum with parts, or an array
                room = True
                then.append(f"now = {name}; {lie}const p{i} = room({self.size(t)}); {self.writer(t)}({a}, p{i})")
                args.append(f"p{i}")
        # A getter of one argument may give back the memory of another one, whose place is known already.
        code = lambda i: i in cols or i not in held and not plain(t := takes[i]["type"]) and t != "text" and not self.flat(t) and not (
            takes[i].get("edit") and isinstance(t, dict) and array(t.get("list") or t["array"], True))      # what may change is a typed array, and those have none
        gives_back = any(map(code, range(len(takes)))) and (cols or len(takes) > 1 and any("= here(" in x for x in early))
        if gives_back:
            then.append("if (gave !== gave_) throw new TypeError('memory.free was called while the arguments of this call were taken')")
        then += last
        for i in held:                                      # last, because a getter of something else may have ended it
            p = takes[i]
            others = [j for j in held if j < i and takes[j]["type"] == p["type"] and (p.get("edit") or takes[j].get("edit"))]
            same = "".join(f"; if (a{i} === a{j}) throw new No('this is the same as {takes[j]['name']}, and one of them may change', '')" for j in others)
            then.append(f"now = {q(p['name'])}; const p{i} = heldAt(a{i}, {q(p['type'])}, {'true' if p.get('edit') else 'false'}){same}")
            args.insert(sum(2 if j in lists else 1 for j in range(i)), f"p{i}")
        if copy:
            wants = " && ".join(f"typeof js?.{n} === 'function'" for n in f["asks"])
            then.insert(0, f"now = 'js'; if (!({wants})) no(js, {q('an object with ' + ' and '.join(f['asks']))})")
            use = [f"heldUse(a{i}, {'true' if takes[i].get('edit') else 'false'})" for i in held]
        # The call, and what it gives.
        door = f"wasm.jscall_{f['name']}({', '.join(args)})"
        cols_ready = " && ".join(f"t{i}" for i in cols)
        if cols:
            flat = " ".join(f"if (t{i}) p{i} = flat_{takes[i]['type']['list']}(t{i}, n{i});" for i in cols)
            by_cols = f"wasm.jscols_{f['name']}({', '.join(f't{x[1:]}' if x[0] == 'p' and int(x[1:]) in cols else x for x in args)})"
            then += [flat] if not f.get("cols") else [f"if (!({cols_ready})) {{ {flat} }}"] if len(cols) > 1 else []
            if f.get("cols"):
                door = f"{cols_ready} ? {by_cols} : {door}"
        gives, fails, own = f["gives"], f.get("fails"), False
        ran = bool(back)
        L = []
        if fails or not gives:
            result = "undefined"
            L.append(f"{'const r = ' if fails else ''}{door}")
        else:
            result = self.word_back(gives, "r")
            L.append(f"const r = {door}" if result else door)
        if result is None or fails and gives:
            held_back = self.is_held(gives)
            result = f"new {gives}$held(MADE, dv.getUint32(out, true))" if held_back else self.get(gives, "out")
            own = self.owns(gives) and not held_back
        elif gives and self.is_held(gives):
            pass
        L.append("look()")
        if fails:
            self.reader(fails)
            L.append(f"if (r >>> 0 >= {0xfe000000}) {{ now = undefined; throw fault({q(fails)}, get_{fails}$s[r & 0xffffff]) }}" if "size" not in self.sums[fails] else "")
        L.append(("now = undefined; " if own or fails else "") + (f"try {{ return {result} }} finally {{ wasm.js_done() }}" if own else f"return {result}" if gives else "return"))
        tidy = [*(["asked_ = was_, calls = on_"] if copy else []), *([f"if (ran) {{ {'; '.join(x.replace('heldUse', 'heldDone') for x in use)} }}"] if use else []), *back, *(["release(low_, many_)"] if room else []), *["backs()"] * bool(back)]
        ran = ran or bool(use)
        head = [f"if (stale{' && !calls' if nested else ''}) mend()"] + (["const low_ = low, many_ = large.length"] if room else []) + (["const sp_ = calls ? wasm.__stack_pointer.value : top, mark_ = calls ? wasm.js_mark() : 0"] if nested else [])
        if gives_back or back:
            head.append("const gave_ = gave")
        if copy:
            head.append("const was_ = asked_, on_ = calls")   # if an argument is refused, nobody has counted this call
            then.append("asked_ = js, calls++")
        # A stop in the middle of a change leaves what JavaScript holds half done, so it ends.
        ends = [i for i in held if takes[i].get("edit")]
        end_ = "".join(f" heldDone(a{i}, true);" * bool(use) + f" heldEnd(a{i});" for i in ends)
        caught = f"if (now === null) {{{end_ if not use else end_} }} " if ends else ""
        lines = [*head, "let now" + ", ran = false" * ran, *early, "try {", *(f"  {x}" for x in [*first, *then, *(["ran = true"] if ran else []), *use, "now = null", *filter(None, L)]),
                 f"}} catch (e) {{ {caught}throw failed(e, {q(f['name'])}, now, {'sp_, mark_' if nested else 'top, 0'}) }}" + (f" finally {{ {'; '.join(tidy)} }}" if tidy else "")]
        return given[1:] if self_of else given, "\n".join(f"      {x}" for x in (["const a0 = this"] if self_of else []) + lines)

    def lent(self, p):
        t = p["type"]
        one = t.get("list") or t["array"]
        return f"a {array(one, True)}" + (f" with {t['n']} elements" if "n" in t else "") + ", because this may change"

    def word_back(self, t, r):
        """What a door gives by itself, as JavaScript has it. None if it lies in `js_out`."""
        if t == "bool":
            return f"{r} !== 0"
        if t == "u64":
            return f"BigInt.asUintN(64, {r})"
        if t == "u32":
            return f"{r} >>> 0"
        if plain(t):
            return r
        if self.flat(t):
            self.reader(t)
            return f"get_{t}$s[{r}]"
        if self.is_held(t):
            return f"new {t}$held(MADE, {r} >>> 0)"

    def owns(self, t):
        if isinstance(t, dict):
            return "list" in t or self.owns(t["array"])
        if t == "text":
            return True
        if plain(t):
            return False
        parts = self.records[t].get("fields", []) if t in self.records else [p for k in self.sums[t]["cases"] if isinstance(k, dict) for p in k["parts"]] if t in self.sums else []
        return any(self.owns(p["type"]) for p in parts)

    def asked(self):
        """What the library calls when it calls JavaScript."""
        out = []
        for a in self.about["asks"]:
            params, args = [], []
            for i, p in enumerate(a["takes"]):
                t = p["type"]
                if t == "text":
                    params += [f"p{i}", f"n{i}"]
                    args.append(f"string(p{i} >>> 0, n{i})")
                elif isinstance(t, dict) and "list" in t:
                    params += [f"p{i}", f"n{i}"]
                    one = t["list"]
                    args.append(f"new {array(one)}(heap.buffer.slice(p{i} >>> 0, (p{i} >>> 0) + n{i} * {SIZE[one]}))" if array(one) else f"Array.from({{ length: n{i} }}, (_, i) => {self.get(one, f'(p{i} >>> 0) + i * {self.size(one)}')})")
                else:
                    params.append(f"p{i}")
                    args.append(self.word_back(t, f"p{i}") or f"{self.reader(t)}(p{i} >>> 0)")
            t = a["gives"]
            call = f"asked_.{a['name']}({', '.join(args)})"
            if t is None:
                body = call
            elif plain(t):
                body = f"const x = {call}; if ({wrong(t, 'x')}) no(x, {q(WANTED[t])}); return {'x ? 1 : 0' if t == 'bool' else 'x'}"
            else:
                body = f"return {self.index(t)}({call}, '')"
            out.append(f"    {a['name']}({', '.join(params)}) {{ try {{ look(); {body} }} catch (e) {{ throw thrown = e instanceof No ? new TypeError(`{a['name']}: what it gave: ${{e.what}}`) : e }} }},\n")
        return "".join(out)

    def exports(self, functions, inside=""):
        """The names outside. Some of them JavaScript would take for words of its own, and some the text `inside` needs for what JavaScript has under them, like `Set`."""
        safe = lambda n: n + "$" if n in RESERVED or re.search(rf"(?<![.\w$]){n}\b", inside) else n
        names = [*(n for n, r in self.records.items() if r.get("held")), *self.columns, *(f["name"] for f in functions if "of" not in f), "memory"]
        odd = [n for n in names if safe(n) != n]
        return ", ".join(n if n not in odd else f"{n}: {safe(n)}" for n in names), "".join(f"export {{ {safe(n)} as {n} }}\n" for n in odd), names


THEIRS = "CODE lib globalThis Object Symbol Map Set WeakMap WeakRef Array Number BigInt String Boolean Math JSON Error TypeError RangeError TextDecoder TextEncoder"      # what the text around the runtime may use


def module(about, wasm, runtime, title):
    """The whole .mjs for Node, Bun and browsers."""
    g, functions = Glue(about), about["functions"]
    nested = bool(about["asks"])
    made, classes = [], []
    for f in functions:
        args, body = g.callable(f, nested)
        text = f"{f['name']}({', '.join(args)}) {{\n{body}\n    }}"
        (classes if "of" in f else made).append((f.get("of"), text))
    asked = g.asked()
    outer, more, names = g.exports(functions, runtime + THEIRS)
    cls = "".join(f"  class {n}$held extends Held {{\n    constructor(key, at) {{ super({q(n)}, {r['size']}, key, at) }}\n{''.join(f'    {t}{chr(10)}' for of, t in classes if of == n)}  }}\n  defineProperty({n}$held, 'name', {{ value: {q(n)} }})\n" for n, r in about["records"].items() if r.get("held"))
    cols = "".join(f"    {n}: {{ columns: (n) => new Columns({q(n)}, [{', '.join(f'[{q(k)}, {T}]' for k, T in fields)}], n) }},\n" for n, fields in g.columns.items())
    body = "\n".join([
        f"  const WHY = {json.dumps(about['kinds'])}, FILES = {json.dumps(about['files'])}, FIRST = {json.dumps(about['first'])}", *(["  let asked_ = null, calls = 0"] if nested else []),
        "  const asked = () => ({" + ("\n" + asked + "  })" if asked else "})"), "  " + runtime.replace("\n", "\n  ").rstrip(), *("  " + x.replace("\n", "\n  ") for x in g.done.values() if x), cls,
        "  return {", *(f"    {t}," for _, t in made), cols + "".join(f"    {n}: {n}$held,\n" for n, r in about["records"].items() if r.get("held")) + "    memory,", "  }"])
    head = f"// {title}, for Node, Bun and browsers. `laser.py build --wasm` wrote this: change the program and not this file.\n"
    lines = [x.rstrip() for x in body.split("\n")]
    return head + f"const CODE = '{base64.b64encode(wasm).decode()}'\n" + f"export const {{ {outer} }} = (() => {{\n" + "\n".join(x for x in lines if x) + "\n})()\n" + more


def shim(title, stem, about):
    """The .mjs for Ibex: the same names, from what the bridge has put into `laser`. What JavaScript holds is a buffer there that only the bridge can
    make, and here is the class around it."""
    g, functions = Glue(about), about["functions"]
    outer, more, names = g.exports(functions, THEIRS)
    held = [n for n, r in about["records"].items() if r.get("held")]
    made, methods = [], {n: [] for n in held}
    for f in functions:
        args = [f"a{i}" for i in range(len(f["takes"]))] + ["js"] * ("asks" in f)
        given = [f"it({a})" if a != "js" and g.is_held(f["takes"][i]["type"]) else a for i, a in enumerate(args)]
        call = f"lib.{f['name']}({', '.join(given)})"
        call = f"new {f['gives']}$held(MADE, {call})" if g.is_held(f["gives"]) else call
        if "of" in f:
            methods[f["of"]].append(f"    {f['name']}({', '.join(args[1:])}) {{ return {call.replace('it(a0)', 'it(this)')} }}\n")
        elif call == f"lib.{f['name']}({', '.join(args)})":
            made.append(f"    {f['name']}: lib.{f['name']},\n")
        else:
            made.append(f"    {f['name']}({', '.join(args)}) {{ return {call} }},\n")
    base = """  const MADE = {}
  let it
  class Held {
    #it
    constructor(made, key, value) { this.#it = key === MADE ? value : made() }
    static { it = (v) => typeof v === 'object' && v !== null && #it in v ? v.#it : v }
    end() { lib.$end(this.#it) }
  }
  if (Symbol.dispose) Object.defineProperty(Held.prototype, Symbol.dispose, { value: Held.prototype.end })
""" if held else ""
    cls = "".join(f"  class {n}$held extends Held {{\n    constructor(key, value) {{ super(lib.$new_{n}, key, value) }}\n{''.join(methods[n])}  }}\n  Object.defineProperty({n}$held, 'name', {{ value: {q(n)} }})\n" for n in held)
    cols = "".join(f"    {n}: {{ columns: (n) => ({{ {', '.join(f'{key(k)}: new {T}(n)' for k, T in fields)} }}) }},\n" for n, fields in g.columns.items())
    return f"""// {title}, for Ibex. `laser.py build --js` wrote this: change the program and not this file.
const lib = globalThis.laser?.[{q(stem)}]
if (!lib) throw new Error({q(f"{stem}.mjs is for Ibex, and whoever runs it has not loaded the library {stem}. For Node, Bun and browsers there is `laser.py build --wasm`")})
export const {{ {outer} }} = (() => {{
{base}{cls}  return {{
{''.join(made)}{cols}{''.join(f'    {n}: {n}$held,{chr(10)}' for n in held)}    memory: {{ array: (T, n) => new T(n), renew: (xs) => xs, free() {{}} }},
  }}
}})()
{more}"""
