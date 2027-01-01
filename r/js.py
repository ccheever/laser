"""A library whose `pub` functions JavaScript can call. LLP 0068.001 and 0068.012 say what each side hands over.

Each function gets a door, and a text beside it says what goes through. In Ibex all doors have one form, `jscall_NAME(args, out)`, so
`one/js/bridge` can call any of them. For WebAssembly `js_glue.py` writes JavaScript for each function, and its door takes plain words. A stop
is a number that comes back, not the end of the process.

`js_laid.py` compiles a function once more that only looks at the fields of a list of records: `jslaid_NAME` reads them in JavaScript's own
objects, and `jscols_NAME` in columns."""
import json
import sys
import tempfile
from pathlib import Path

from generic import outward
from js_laid import Versions, byte, laid
from js_types import RESERVED, ARRAYS, Unheard, hear, layout, tables, types
from js_units import build_units, parts_of
from laws import HERE, library
from names import FIT, HOST, KINDS, MEMORY, all_or_none
from program import MOST, Program, cid, listed, loan, number, real, say, waits, word
from syntax import Wrong

FAILED, THROWN = 0xfe000000, 0xff000000                     # what a door gives back besides a stop: a failure, and an error of JavaScript that goes through
TAKEN = {"memory", "Error", "Disposable", "Symbol", *ARRAYS.values()}      # names that the .mjs and the .d.ts need themselves


class JsProgram(Versions, Program):
    """A program as JavaScript meets it. `of` makes one from a program that is ready to ship."""

    @classmethod
    def of(cls, g, wasm, path):
        g.__class__ = cls
        g.second, g.versions = {}, {}                       # second versions of functions: which is one of what, and what each is called
        g.told, g.walls, g.not_told = [], {}, []             # what goes through each door, the C of each by what it calls, and what has no door
        g.wasm, g.folder, g.walks, g.apart = wasm, path.parent, {}, False
        g.laid_too = not wasm                               # WebAssembly sees no objects
        g.held = {t[1] for d in g.fns("pub") for mode, _, t in g.params(d) if mode == "edit" and isinstance(t, tuple) and t[0] == "struct"}
        g.asks = {}                                         # `extern fn`s that JavaScript has to bring along
        g.made = {n: x for n, x in g.made.items() if x.get("wrong")}      # compiled before anybody knew of JavaScript
        return g

    # What JavaScript is asked for: an `extern fn` without a .c beside its file.
    def brought(self, name):
        d = self.decls.get(name, " ")
        return d[0] == "extern" and not (self.folder / self.files[d[1] >> 16]).with_suffix(".c").exists()

    def asks_of(self, d):
        """The functions of JavaScript that this may call, however far down."""
        self.function(d)
        calls = {n for x in self.reached([self.cname(d)]).values() for n in x["calls"]}
        return sorted(x[2] for x in self.fns("extern") if self.brought(x[2]) and self.cname(x) in calls)

    def cname(self, d):
        """C has functions of its own, so one of JavaScript that is called `write` gets another name there."""
        return f"ask_{d[2]}" if self.brought(d[2]) else super().cname(d)

    def ask(self, name):
        """What goes through a call the other way."""
        if name not in self.asks:
            d, own = self.decls[name], self.params(self.decls[name])
            gives = self.function(d)["gives"]
            if gives is not None and not (number(gives) or gives == "bool" or self.flat(gives)):
                raise Unheard(f"{name} would give {say(gives)}, and JavaScript can only give a word back in the middle of a call")
            if any(mode == "edit" for mode, _, _ in own):
                raise Unheard(f"{name} would change something of ours, and JavaScript is only shown it")
            takes = [{"name": n, "type": hear(self, raw, d[1])} for (_, n, _), (_, _, raw) in zip(own, d[3])]
            if of := next((p["type"] for p in takes if str(p["type"]) in self.held), ""):
                raise Unheard(f"{name} would be shown a {of}, and JavaScript only has those that it holds itself, because a `pub fn` changes one. Give it the parts that it needs")
            self.asks[name] = {"name": name, "takes": takes, "gives": hear(self, d[4], d[1]) if d[4] else None}
        return self.asks[name]

    # Doors.
    def door(self, d):
        """Instead of what C sees."""
        why = self.shut(d)
        if why:
            if (d[2], why) not in self.not_told:
                self.not_told.append((d[2], why))
            return ""
        params, name, asks = self.params(d), d[2], self.asks_of(d)
        gives, fails = self.function(d)["gives"], None
        about = {"name": name, "at": d[1], "takes": [], "gives": None}
        raw = d[4]
        if isinstance(gives, tuple) and gives[0] == "or":
            about["fails"], raw = gives[2][1], raw[1]
        if raw:
            about["gives"] = hear(self, raw, d[1])
        lists = [i for i, (_, _, t) in enumerate(params) if loan(t) and isinstance(t[1], tuple)]
        which = {"laid": frozenset(), "cols": frozenset(i for i in lists if self.can_lie(params[i][2], "cols"))}
        for i in lists if self.laid_too and not asks else ():          # while JavaScript runs, its objects move
            if params[i][0] == "read" and self.can_lie(params[i][2], "laid") and self.version(name, which["laid"] | {i}, "laid"):
                which["laid"] |= {i}
        for i, ((mode, n, t), (_, _, x)) in enumerate(zip(params, d[3])):
            about["takes"].append({"name": n, "type": hear(self, x, d[1]), **({"edit": True} if mode == "edit" else {}), **({"laid": True} if i in which["laid"] else {}), **({"columns": True} if i in which["cols"] else {})})
        text = [self.door_text(d, f"jscall_{name}")]
        if which["laid"]:
            text.append(self.door_text(self.decls[self.version(name, which["laid"], "laid")], f"jslaid_{name}"))
        if which["cols"] and (second := self.version(name, which["cols"], "cols")):
            about["cols"] = True
            text.append(self.door_text(self.decls[second], f"jscols_{name}"))
        if asks:
            about["asks"] = asks
        if params and isinstance(params[0][2], tuple) and params[0][2][0] == "struct" and params[0][2][1] in self.held:
            about["of"] = params[0][2][1]
        if not any(x["name"] == name for x in self.told):
            self.told.append(about)
        return "\n".join(text)

    def shut(self, d):
        """Why JavaScript cannot call this one, or None."""
        if waits(d[5]):
            return "it waits, and nobody there would go on with it"
        for mode, n, _ in self.params(d):
            if mode == "shared":
                return f"other threads may change {n} meanwhile, and JavaScript lends nothing like that"
        n = None
        try:
            for (mode, n, t), (_, _, raw) in zip(self.params(d), d[3]):
                x = hear(self, raw, d[1])
                if mode == "edit" and not (isinstance(t, tuple) and t[0] == "struct"):
                    many = t[1] if isinstance(t, tuple) and t[0] in ("loan", "array") else None
                    if not (number(many) or many == "bool" or loan(t) and self.can_lie(t, "cols")):
                        raise Unheard(f"it would change {say(t)}, and {'JavaScript cannot see that a word has changed, so give it back' if number(t) or t == 'bool' or self.flat(t) else 'JavaScript has its own copy of that. Put it into a record, and JavaScript holds the record' if listed(t) else 'JavaScript can only lend what lies in memory as words'}")
            n = None
            gives = self.function(d)["gives"]
            if gives is not None:
                raw = d[4][1] if gives[0] == "or" else d[4]
                if loan(gives):
                    raise Unheard("a loan")
                if raw:
                    hear(self, raw, d[1])
            for n in self.asks_of(d):
                self.ask(n)
        except Unheard as e:
            return f"{n}: {e}" if n else str(e)

    def value(self, t, i):
        """An argument as C takes it. In Ibex all of them lie in a row, and for WebAssembly each is a word of its own."""
        v, n = (f"p{i}", f"n{i}") if self.wasm else (f"a[{i}].v", f"a[{i}].n")
        if laid(t):
            return f"l{i}"
        if loan(t):
            return f"({self.c(t)}){{({self.at(t[1])} *)(uintptr_t){v}, (u32){n}}}"
        if listed(t):                                       # it is only read, so nobody asks whom it belongs to
            return f"&({self.c(t)}){{({self.at(t[1])} *)(uintptr_t){v}, (u32){n}, (u32){n}}}"
        if number(t) or t == "bool" or self.flat(t):
            return f"({self.c(t)}){v}" if self.wasm else f"({t})of_bits_u64({v})" if real(t) else f"({self.c(t)}){v}"
        return f"({self.at(t)} *)js_it_({v})" if t[0] == "struct" and t[1] in self.held else f"({self.at(t)} *)(uintptr_t){v}"

    def before(self, d):
        """What a door does first: look at lengths, and take up lists that lie elsewhere."""
        out, most, many = [], f"stops({'AT$' * self.apart}{d[1] | HOST << 24});", lambda fields: min((self.most(x) for _, x in fields), default=MOST)
        for i, (_, _, t) in enumerate(self.params(d)):
            v, n = (f"p{i}", f"n{i}") if self.wasm else (f"a[{i}].v", f"a[{i}].n")
            if laid(t) and t[0] == "laid":
                fields = self.heard(t[1])
                out.append(f"const JsLaid *l{i}_ = (const JsLaid *)(uintptr_t){v}; {self.c(t)} l{i} = {{l{i}_->cage, l{i}_->at, l{i}_->len{''.join(f', l{i}_->fields[{k}]' for k in range(len(fields)))}}}; if (l{i}.len > {many(fields)}u) {most}")
            elif laid(t):
                fields = self.heard(t[1])
                out.append(f"if ({n} > {many(fields)}u) {most} void *const *l{i}_ = (void *const *)(uintptr_t){v}; {self.c(t)} l{i} = {{{', '.join(f'({byte(x) or self.at(x)} *)l{i}_[{k}]' for k, (_, x) in enumerate(fields))}, (u32){n}}};")
            elif loan(t) or listed(t):
                out.append(f"if ({n} > {self.most(t[1])}u) {most}")
        return out

    def door_text(self, d, name):
        made, params = self.function(d), self.params(d)
        L, gives, stop = self.before(d), made["gives"], f"stops({'AT$' * self.apart}{d[1] | MEMORY << 24});"
        fails = isinstance(gives, tuple) and gives[0] == "or"
        t, r = (gives[1], "r.x") if fails else (gives, "r")
        held = isinstance(t, tuple) and t[0] == "struct" and t[1] in self.held
        edits = [i for i, (mode, _, x) in enumerate(params) if mode == "edit" and isinstance(x, tuple) and x[0] == "struct"]
        owners = [i for i in edits if self.owns(params[i][2])]
        if held:                                            # what JavaScript will hold has a block of memory for itself, and there has to be one
            L.append(f"JsOwner *o = js_owner_(sizeof({self.c(t)})); if (!o) {stop}")
        call = f"{self.cname(d)}({', '.join(self.value(x, i) for i, (_, _, x) in enumerate(params))})"
        L.append(f"{self.c(gives)} r = {call};" if gives else call + ";")
        yes = []                                            # what is done with a value, if there is one
        if t is not None and self.owns(t):
            if held:
                yes.append(f"{self.walk(t)}(&{r}, &o->blocks);")
            else:
                yes.append(f"{self.walk(t)}(&{r}, &js_left_);")
        if held:
            yes.append(f"memcpy(js_it_((uintptr_t)o), &{r}, sizeof {r}); js_move_(o, &o->blocks);")
        elif t is not None:
            yes.append(self.plain(t, r))
        given = "" if t is None else self.give(t, r, held, fails)
        yes.append(given)
        L += [f"if (!r.why) {{ {' '.join(filter(None, yes))} }}"] if fails else yes
        if held and fails:
            L.append("else js_free_(o);")
        L += [f"{self.walk(params[i][2])}(js_it_({self.word(i)}), &js_owner_of_({self.word(i)})->blocks);" for i in owners] if len(owners) > 1 else [f"js_keep_({self.word(i)});" for i in owners]
        why = f"r.why ? {FAILED}u | ((u32)r.why - 1) : 0" if fails else "0"
        L = " ".join(filter(None, L))
        if not self.wasm:
            self.walls[self.cname(d)] = f"{self.mark(d[1])}JS_DOOR u32 {name}(const JsArg *a, void *out) {{ JS_CALL({why if fails else ''}, {L}) }}"
            return self.walls[self.cname(d)]
        outer = []
        for i, (_, _, x) in enumerate(params):
            outer += [f"u32 p{i}", f"u32 n{i}"] if loan(x) or listed(x) or laid(x) else [f"{'f64' if real(x) else x if number(x) else 'u32'} p{i}"]
        back = "u32" if fails else self.back(t, held)
        self.walls[self.cname(d)] = f"{self.mark(d[1])}JS_DOOR {back} {name}({', '.join(outer) or 'void'}) {{ JS_CALL({why if fails else 'js_r_' if back != 'void' else ''}, {L}) }}"
        return self.walls[self.cname(d)]

    def word(self, i):
        return f"p{i}" if self.wasm else f"a[{i}].v"

    def back(self, t, held):
        """What a door for WebAssembly gives by itself. The rest it leaves in `js_out`."""
        return "void" if t is None else "u32" if held or t == "bool" or self.flat(t) else "f64" if real(t) else t if t in ("u64", "i64") else ("u32" if t[0] == "u" else "i32") if word(t) else "void"

    def give(self, t, r, held, fails):
        out = "js_out" if self.wasm else "out"
        if held:
            r, c = "(uintptr_t)o", "u64"
        elif number(t) or t == "bool" or self.flat(t):
            c = (t if self.wasm else "f64") if real(t) else "u64"        # WebAssembly reads it from there as what it is
        else:
            return f"memcpy({out}, &{r}, sizeof {r});"
        if self.wasm and not fails:
            return f"{self.back(t, held)} js_r_ = {r};"
        return f"*({c} *){out} = ({c}){r};"

    def plain(self, t, c):
        """There is one NaN for JavaScript, because Ibex keeps its pointers in the bits of the others."""
        if real(t):
            return f"if ({c} != {c}) {c} = NAN_{t};"
        return ""

    def walk(self, t):
        """A C function that puts the blocks of this owner, however deep, on a list."""
        c, name = self.c(t), f"js_own_{self.c(t)}"
        if name not in self.walks:
            with all_or_none(self.walks):
                self.walks[name] = ""
                each = lambda x, place: f"{self.walk(x)}(&{place}, to);" if self.owns(x) else ""
                if listed(t):
                    L = [f"for (u32 i = a->len; i--;) {{ JUMP; {each(t[1], 'a->p[i]')} }}"] * self.owns(t[1]) + ["if (a->room) js_move_(a->p, to);"]
                elif t[0] == "array":
                    L = [f"for (u32 i = 0; i < {t[2]}; i++) {{ JUMP; {each(t[1], 'a->a[i]')} }}"]
                elif t[0] == "struct":
                    L = [each(x, f"a->{cid(n)}") for n, x in self.fields(t)]
                else:
                    L = [f"if (a->tag == {i}) {{ {' '.join(each(x, f'a->u.{cid(k)}.{cid(n)}') for n, x in fs)} }}" for i, (k, fs) in enumerate(self.cases(t))]
                self.walks[name] = f"static void {name}({c} *a, JsBlock **to) {{ {' '.join(L)} }}"
                self.walks[name] = self.walks.pop(name)         # after those that it calls
        return name

    @property
    def doors(self):
        return self.walls.keys()

    def bodies(self, roots, ships=False):
        """The doors come after these, and what the doors need comes before them."""
        out = super().bodies(sorted({*self.doors, *(self.cname(d) for d in self.alone() if d[0] != "anyfn")}), ships)
        return [*(self.stub(i, n) for i, n in enumerate(self.asks)), *out, *self.walks.values()]

    def stub(self, i, name):
        """An `extern fn` that JavaScript answers. WebAssembly calls out by itself."""
        d = self.decls[name]
        if self.wasm:
            self.externs[self.cname(d)] = f'__attribute__((import_module("js"), import_name("{name}"))) {self.externs[self.cname(d)]}'
            return ""
        gives, args = self.function(d)["gives"], []
        for _, n, t in self.params(d):
            args.append(f"{{(u64)(uintptr_t)p_{n}, n_{n}}}" if loan(t) else f"{{(u64)(uintptr_t)p_{n}}}" if not self.small(t) else f"{{bits_f64(p_{n})}}" if real(t) else f"{{(u64)p_{n}}}")
        back = f"return ({self.c(gives)}){'of_bits_u64(r)' if real(gives) else 'r'};" if gives else ""
        return f"{self.made[self.cname(d)]['head']} {{ JsArg a[] = {{{', '.join(args) or '{0}'}}}; u64 r = 0; if (js_ask({i}, a, &r)) js_stop_({THROWN - (1 << 32)}); {back} }}"


def instead(text, old, new):
    """If laws.py writes this line in another way one day, nobody would notice that a stop ends the process or leaves its lists behind."""
    if text.count(old) != 1:
        raise AssertionError(f"js.py looked for one `{old}`, and there are {text.count(old)}")
    return text.replace(old, new)


def for_js(g, path, wasm=False, apart=False):
    """The C of a library for JavaScript, and what the other side has to know. `g` is ready to ship. With `apart` it is in pieces: see js_units.py."""
    g = JsProgram.of(g, wasm, path)
    text = parts = parts_of(g) if apart else library(g)
    used = [t for f in g.told for t in [p["type"] for p in f["takes"]] + [f["gives"]]] + [t for a in g.asks.values() for t in [p["type"] for p in a["takes"]] + [a["gives"]]] + [f["fails"] for f in g.told if "fails" in f]
    records, sums, checks = tables(g, [t for t in used if t], 4 if wasm else 8)
    if not g.errors:
        names = [*records, *sums, *(f"{n}Columns" for n in records), *(f["name"] for f in g.told if "of" not in f)]
        errors = {f"{f['fails']}Error": f["fails"] for f in g.told if "fails" in f}      # what is thrown has a type there, see js_types.py
        for n in names:
            if n in errors:
                g.errors.append(Wrong(g.decls[n][1] if n in g.decls else 0, f"in TypeScript, {n} is what is thrown for a {errors[n]}, so this needs another name"))
        for n in names:
            if n == "then":
                g.errors.append(Wrong(g.decls[n][1], "JavaScript takes a module with a `then` for a promise, so this needs another name"))
            if n in TAKEN or names.count(n) > 1 or n in records and n in RESERVED:
                at = g.decls[n][1] if n in g.decls else 0
                g.errors.append(Wrong(at, f"JavaScript needs the name {n} for something else here"))
        for r, x in records.items():
            methods = [f["name"] for f in g.told if f.get("of") == r]
            for n in {"end", "constructor"} & set(methods):
                g.errors.append(Wrong(g.decls[n][1], f"`end` and `constructor` are there for every {r} in JavaScript, so no function that takes one first can have this name"))
    if g.errors:
        return "", {}
    about = {"form": 2, "kinds": [*KINDS[:HOST], "a list has more than 2147483647 elements or 4000000000 bytes", *KINDS[HOST + 1:]], "files": g.files, "first": g.first, "heap": {"small": 4, "yes": 39, "number": 8}, "records": records, "sums": sums, "functions": g.told, "asks": list(g.asks.values()), "shut": [{"name": n, "why": why} for n, why in g.not_told]}
    if apart:
        parts.finals["what both sides take for granted"] = "\n".join(checks)
        return parts, about
    text = instead(text, f'#include "{HERE}/rt.h"', f'#include "{HERE}/js.h"')
    if "lists.h" in text:
        text = instead(text, f'#include "{HERE}/lists.h"', f'#define AGAIN(p, n) js_again_(p, n)\n#define GIVE_BACK(p) js_free_(p)\n#include "{HERE}/lists.h"')
    return "#define JS_DEEP 1\n" * ("js_deep_(" in text) + "#define JS_LISTS 1\n" * bool(g.lists() or g.held or g.asks) + text + "\n".join(checks) + "\n", about


def seen(tool, g, about):
    """What JavaScript sees of it: no name has its file in front only because another file has one that is called the same."""
    def safe(n):
        if n in TAKEN or n in RESERVED:
            raise tool.Mistakes(f"JavaScript needs the name {n} for something else here")
        return n
    return json.loads(outward(g, json.dumps(about), safe)) if g.plan.outer else about


def ready(tool, path, wasm, whole, without=()):
    """The program, its C, and what the other side has to know. The C is a text, or pieces if it can be several files and nobody wants the `whole` as one."""
    g = tool.ready(path, without=without)
    if g.raw or g.devices:
        raise tool.Mistakes(f"{', '.join([*g.raw, *sorted(g.devices)])}: a library for JavaScript takes nothing that is `raw`")
    try:
        text, about = for_js(g, path, wasm, not (whole or g.turned or g.asm or g.ships))      # blocks are proved for the C file that they are in
    except Wrong as e:
        tool.check(g)                                       # this says it with all others
        raise tool.Mistakes(f"{g.where(e.at)}: {e.what}") from e
    tool.check(g)
    if not about["functions"]:
        raise tool.Mistakes("\n".join([f"{path.name} has no function that JavaScript can call", *(f"  {x['name']}: {x['why']}" for x in about["shut"])]))
    for x in about["shut"]:
        print(f"JavaScript cannot call {x['name']}: {x['why']}", file=sys.stderr)
    return g, text, about


def build_js(tool, path, out, flags, whole, without=()):
    """`tool` is laser.py, as it runs."""
    g, text, about = ready(tool, path, False, whole or out.suffix == ".c", without)
    said = json.dumps(seen(tool, g, about), separators=(",", ":")).replace("AT$", "\\u0041T$")      # which is a place in the C of a unit
    last = f"JS_DOOR const char js_about[] = {json.dumps(said)};\n"
    if out.suffix == ".c":
        tool.promised(g, text, out)
        return out.write_text(tool.STYLE + text + last) and 0
    with tempfile.TemporaryDirectory() as d:
        if not isinstance(text, str):
            if not build_units(tool, text, "", {"js_about": last}, [*tool.CLANG[1:], *(flags or tool.SHIPPED), "-fvisibility=hidden"], tool.objects(path), d, out, linked=(*tool.shared(out), "-fPIC")):
                return build_js(tool, path, out, flags, True, without)
        else:
            c = Path(d, out.stem + ".c")
            c.write_text(text + last)
            tool.compile_([*(flags or tool.SHIPPED), *tool.apart(text), *tool.shared(out), "-fPIC", "-fvisibility=hidden", "-o", out, c, *tool.objects(path)])
            tool.promised(g, text, out, how=[*tool.CLANG[1:], *(flags or ())])
    from js_glue import shim
    out.with_suffix(".mjs").write_text(shim(path.name, out.stem, seen(tool, g, about)))
    typed(out.with_suffix(""), outward(g, types(g, path.name, about, True)))
    bad = tool.other(g, out)                                # instructions that are not in there as they were judged
    return build_js(tool, path, out, flags, whole, (*without, *bad)) if bad else 0


def typed(stem, text):
    """TypeScript looks for the types of an .mjs in a .d.mts."""
    Path(f"{stem}.d.mts").write_text(text)


def for_whom(tool, a):
    """What laser.py does with `build --js` and `build --wasm`."""
    if a.js:
        return build_js(tool, a.file, a.o, a.flags.split(), a.whole)
    from js_wasm import build_wasm
    return build_wasm(tool, a.file, a.wasm, a.flags.split(), a.whole)
