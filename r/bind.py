"""What other languages need to call a program, and what it needs of them: `build FILE -o OUT.h` for C and C++, `build FILE -o OUT.rs` for Rust.

Both are written from the same declarations that the doors come from, and nobody has to add anything. How large a record is and where its parts lie comes from `layout`. Before
anything is written, Clang holds that against the library's own C, and what is written makes the compiler on the other side do the same.

- A record is a record there. If its words don't lie where others would put them, it is packed, and whoever builds this hears what to write to change that.
- What owns a list is a handle: zeros at first, and nobody looks inside. In Rust it is given back by itself.
- A case of a sum without parts is its number when it is handed over, and in memory it is which case it is. If these differ, they are two types: `Shade` and `ShadeAt`.
- What threads share is made of atomics in Rust: `shared r: Ring` takes a `&SharedRing`.
- Rust can't write what a door would refuse: nulls, overlaps, a case that isn't there. A length goes through as it is, and the door looks at all of its 64 bits.
- An `extern fn` without a .c beside its file is asked of the module around OUT.rs, by its name. Its type has to be exactly the right one, or Rust refuses it."""
import re
import tempfile
from pathlib import Path

from generic import outward
from js_types import comment, even, layout
from laws import library
from names import plain
from program import C_WORDS, cid, listed, loan, number, real, say, waits, word
from syntax import Wrong
from units import named

RUST = set("abstract as async await become box break const continue do dyn else enum extern false final fn for gen if impl in let loop macro match mod move mut override priv pub ref return static struct "
           "trait true try type typeof unsafe unsized use virtual where while yield".split())
CPP = C_WORDS | set("alignas alignof and and_eq bitand bitor catch char8_t char16_t char32_t class compl concept consteval constexpr constinit const_cast co_await co_return co_yield decltype delete dynamic_cast "
                    "explicit export friend mutable namespace new noexcept not not_eq nullptr operator or or_eq private protected public reinterpret_cast requires static_assert static_cast template this "
                    "thread_local throw try typeid typename using virtual wchar_t xor xor_eq offsetof linux unix NULL EOF assert "
                    "size_t rsize_t ptrdiff_t max_align_t nullptr_t SIZE_MAX RSIZE_MAX PTRDIFF_MAX PTRDIFF_MIN SIG_ATOMIC_MAX SIG_ATOMIC_MIN WCHAR_MAX WCHAR_MIN WINT_MAX WINT_MIN".split())
WIDE = re.compile(r"u?int(_least|_fast)?(\d+|ptr|max)_t|U?INT(_LEAST|_FAST)?(\d+|PTR|MAX)_(MAX|MIN|C|WIDTH)")      # what <stdint.h> has as well
C_NAMES = {**{t: f"{'u' * (t[0] == 'u')}int{t[1:]}_t" for t in ("u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64")}, "f32": "float", "f64": "double", "bool": "bool"}


class Side:
    """What both languages have in common: which types are needed, in which order, and what is checked."""

    def __init__(self, tool, path):
        self.tool, self.path, self.L, self.done, self.checks, self.notes, self.made = tool, path, [], set(), [], [], {}
        self.text, self.g = tool.known(path, tool.one) or (None, tool.program(path))
        g = self.g
        self.text = self.text or library(g, quick=False)
        tool.check(g)
        self.doors = [d for d in g.fns("pub") if not waits(d[5])]
        self.externs = g.fns("extern")
        self.notes += [f"{g.where(d[1])}: {d[2]} waits, so nobody else can call it. Write a `pub fn` that makes its next step" for d in g.fns("pub") if waits(d[5])]
        for d in self.doors + self.externs:
            for _, n, t in g.params(d):
                if g.owns(t) and d[0] == "extern" or t == "Luck":
                    raise Wrong(d[1], f"{n} is {say(t)}, and " + ("only laws have that" if t == "Luck" else f"C and Rust are lent pieces and words, and nothing that has a list. Write `{n}: {say(t[1])}[]`" if listed(t) else "what has a list in it stays here. Lend its lists one by one, as in `xs: u8[]`"))
            gives = self.gives(d)
            if gives and not g.small(gives) and (gives[0] != "struct" or g.owns(gives)):
                raise Wrong(d[1], f"{d[2]} can't be given {say(gives)} by C or Rust, so lend it a place for that: `edit to: {say(gives[1] if gives[0] == 'or' else gives)}`")
        self.odd = {t: g.numbers(t) != list(range(len(g.cases(t)))) for t in (("enum", d[2]) for d in g.fns("enum")) if g.flat(t)}
        reach = set().union(*(g.reach(d[2], calls=False) for d in self.doors + self.externs))
        for d in [*(g.decls[n] for n in g.order if n in reach), *self.doors, *self.externs]:
            if d[2][:2] == "__":
                raise Wrong(d[1], f"names that begin with __ belong to C and to what this file needs itself, so {d[2]} needs another one")
        for d in (g.decls[n] for n in g.order if n in reach or BEFORE[0]):       # numbers that these functions speak of, and all if none can clash. One without a type may be too large for all of them
            if d[0] == "const" and (d[3] is None or word(d[3])) and (v := g.const(d[4], want=d[3])) is not None and -1 << 63 <= v < 1 << 64:
                self.constant(d[2], d[3] or ("u32" if 0 <= v < 1 << 32 else "u64" if v > 0 else "i32" if v >= -1 << 31 else "i64"), v)
            elif d[0] == "enum" and g.flat(("enum", d[2])):
                self.need(("enum", d[2]))
        for d in self.doors + self.externs:
            for mode, _, t in g.params(d):
                self.need(t, mode == "shared", not (g.small(t) and mode == "read"))
            self.need(self.gives(d))

    def gives(self, d):
        return self.g.to_c(d)[0] if d[0] == "pub" else self.g.function(d)["gives"]

    def a_list(self, t):
        n = of = say(t[1])
        if not of.isidentifier():                           # a list of lists has brackets in its name
            n = self.g.c(t[1])
            while n in self.g.decls:                        # and a record with that name may have a list of its own
                n += "_"
        return self.only(f"list_{n}", say(t))

    def only(self, n, what, d=None):
        """A name that is made here, for this and for nothing else."""
        if n in self.g.decls:
            raise Wrong(self.g.decls[n][1], f"in Rust and C, {n} stands for {what}, so this needs another name")
        other, at = self.made.setdefault(n, (what, d))
        if other != what:
            raise Wrong((d or at)[1], f"in Rust and C, {n} stands for {other} and for {what}, so one of them needs another name")
        return n

    def need(self, t, shared=False, place=False):
        """This type is spoken of: as something that is handed over, or as a `place` in memory."""
        g = self.g
        while isinstance(t, tuple) and t[0] in ("loan", "array"):
            t, place = t[1], True
        if not isinstance(t, tuple) or (t, shared, place and g.flat(t)) in self.done:
            return
        self.done.add((t, shared, place and g.flat(t)))
        if g.flat(t):
            if not place or self.odd[t]:
                return self.cases(t, place)
            return self.need(t)
        own, (size, to, rows) = g.owns(t), layout(g, t)
        d = g.decls[t[1]] if t[0] != "list" else None
        if d and d[0] not in ("struct", "enum"):
            raise Wrong(d[1], f"what {d[2]} keeps while it waits stays here")
        c = g.c(t)
        self.checks.append(f"_Static_assert(sizeof({c}) == {size}, \"{c}\");")
        if own:
            return self.handle(t, self.name(t), size // to, to, f"end_{t[1] if d else f'list_{say(t[1])}'}")
        parts = [(n, x, at, f"{cid(n)}") for n, x, at in rows] if d[0] == "struct" else [(n, x, at, f"u.{cid(k)}.{cid(n)}") for k, fs in rows for n, x, at in fs]
        self.checks += [f"_Static_assert(__builtin_offsetof({c}, {way}) == {at}, \"{c} {way}\");" for _, _, at, way in parts]
        for _, x, *_ in parts:
            self.need(x, shared, True)
        tight = g.size(t) is not None
        packed = tight and size > 1 and g.even(t) == 1 and not all(g.even(x) == 1 for _, x, _ in rows)
        if shared and packed:
            raise Wrong(d[1], f"{t[1]} has {size} bytes, and where threads share it, others need it to end at a multiple of its largest word. Write `_: u8[{-size % max(g.even(x) for _, x, _ in rows)}]` at its end")
        if d[0] == "struct" and not shared:
            self.gaps(d, rows, size, packed)
        self.record(t, d, size, to, rows, packed, shared)

    def gaps(self, d, rows, size, packed):
        """If others would leave gaps in this record, or C has left some, say what to write."""
        g, at, most, write = self.g, 0, 1, []
        for n, x, _ in rows:
            much, to = layout(g, x)[:2]
            if at % to:
                write.append(f"`_: u8[{-at % to}]` in front of {n}")
            at, most = even(at, to) + much, max(most, to)
        write += [f"`_: u8[{-at % most}]` at its end"] * bool(at % most)
        if write:
            why = "its words don't lie where C and Rust would put them, so there it is packed, and Rust can't borrow its parts" if packed else "it has gaps that nobody wrote, and what is in them is left to chance"
            self.notes.append(f"{g.where(d[1])}: {d[2]}: {why}. Write {' and '.join(write)}, or put larger parts first")

    def verified(self):
        """Clang holds what was said about types against the library's own C."""
        with tempfile.TemporaryDirectory() as d:
            c = Path(d, "types.c")
            c.write_text("\n".join([self.text, *(x for n, x in named(self.g).items() if x in self.g.types and not re.search(rf"\b{n}\b.*;\n", self.text)), *self.checks]))
            self.tool.compile_(["-fsyntax-only", c])

    def told(self, d):
        """What stands above a declaration, as a comment. In Rust they are inside each other."""
        lines = comment(self.g, d[1])
        return [x[:3] + x[3:].replace("/*", "/ *") for x in lines]

    def safe(self, n):
        """A name of a type, a part or a parameter that nothing else has: `int` is `int_` there, and then `int_` has to be `int__`."""
        bare = n.rstrip("_")
        return n + "_" if bare in self.words or self.words is CPP and WIDE.fullmatch(bare) or re.match(r"__|_[A-Z]", n) else n      # what begins like this is C's, and this file's own


class Rust(Side):
    words = {"self", "Self", "super", "crate"}

    def __init__(self, *a):
        self.both = []                                      # records that threads share, and perhaps nobody else asks for them
        super().__init__(*a)

    def safe(self, n):
        return f"r#{n}" if n in RUST else super().safe(n)

    def name(self, t, shared=False, place=False):
        """A type as it stands in Rust."""
        if not isinstance(t, tuple):
            return f"::core::sync::atomic::Atomic{t.upper()}" if shared else t
        if t[0] in ("array", "loan"):
            return f"[{self.name(t[1], shared, True)}{f'; {t[2]}' if t[0] == 'array' else ''}]"
        if listed(t):
            return self.a_list(t)
        new = "Shared" * shared + t[1] + "At" * (place and self.odd.get(t, False))
        return self.safe(new if new == t[1] else self.only(new, f"{t[1]} {'where threads share it' if shared else 'in memory'}", self.g.decls[t[1]]))

    def constant(self, name, t, v):
        if re.fullmatch(r"[xypn]|n_\w+", name) or any(n == name for d in self.doors + self.externs for _, n, _ in self.g.params(d)):
            raise Wrong(self.g.decls[name][1], f"Rust takes a parameter {name} for this constant, so one of them needs another name. In Rust, constants are written in capitals")
        self.L.append(f"pub const {self.safe(name)}: {t} = {v};")

    def zeros(self, n, more=""):
        self.L.append(f"impl {n} {{ /// Zeros.\n    pub const fn new() -> Self {{ {more or 'unsafe { ::core::mem::zeroed() }'} }} }}\nimpl ::core::default::Default for {n} {{ fn default() -> Self {{ {more or 'unsafe { ::core::mem::zeroed() }'} }} }}")

    def cases(self, t, place):
        n, all_ = self.name(t, place=place), [self.safe(k) for k, _ in self.g.cases(t)]
        numbers = list(range(len(all_))) if place else self.g.numbers(t)
        bits = "u32" if self.odd[t] and not place else self.g.tag(t)
        if len(set(numbers)) < len(numbers):
            raise Wrong(self.g.decls[t[1]][1], f"two cases of {t[1]} have the same number, so nobody can say which one it means")
        self.L += [*self.told(self.g.decls[t[1]]), f"#[repr({bits})] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]", f"pub enum {n} {{ {', '.join(f'{k} = {i}' for k, i in zip(all_, numbers))} }}"]
        self.zeros(n, f"Self::{all_[0]}")
        if place and self.odd[t]:
            self.need(t)
            for a, b in (n, self.name(t)), (self.name(t), n):
                self.L.append(f"impl ::core::convert::From<{a}> for {b} {{ fn from(__x: {a}) -> Self {{ match __x {{ {', '.join(f'{a}::{k} => Self::{k}' for k in all_)} }} }} }}")

    def handle(self, t, n, many, to, end):
        self.L += [*(self.told(self.g.decls[t[1]]) if t[0] != "list" else []), f"#[repr(C)] pub struct {n} {{ own: [u{8 * to}; {many}] }}",
                   'const _: () = assert!(::core::mem::size_of::<*const u8>() == 8, "lists have 16 bytes only where a pointer has 8");']
        self.zeros(n, f"Self {{ own: [0; {many}] }}")
        if end in self.g.finals:
            self.L.append(f"impl ::core::ops::Drop for {n} {{ fn drop(&mut self) {{ unsafe extern \"C\" {{ #[link_name = \"{end}\"] fn {end}(x: *mut {n}); }} unsafe {{ {end}(self) }} }} }}")

    def record(self, t, d, size, to, rows, packed, shared):
        n, g = self.name(t, shared), self.g
        ty = lambda x: self.name(x, shared, True)
        derive = "Debug" if shared else "Clone, Copy, Debug, PartialEq" + ", Eq, Hash" * (not g.reals(t))
        self.L += [*self.told(d), f"#[repr(C{', packed' if packed else ', u32' if d[0] == 'enum' else ''})] #[derive({derive})]"]
        if d[0] == "struct":
            self.L.append(f"pub struct {n} {{ {', '.join(f'pub {self.safe(f)}: {ty(x)}' for f, x, _ in rows)} }}")
        else:
            self.L.append(f"pub enum {n} {{ {', '.join(self.safe(k) + (' { ' + ', '.join(f'{self.safe(f)}: {ty(x)}' for f, x, _ in fs) + ' }' if fs else '') for k, fs in rows)} }}")
        self.zeros(n)
        sure = [f"size_of::<{n}>() == {size}", f"align_of::<{n}>() == {1 if packed else to}"]
        sure += [f"offset_of!({n}, {self.safe(f)}) == {at}" for f, _, at in rows] if d[0] == "struct" else []
        self.L.append(f"const _: () = {{ use ::core::mem::*; assert!({' && '.join(sure)}); }};")
        for i, (k, fs) in enumerate(rows if d[0] == "enum" else ()):         # `offset_of!` doesn't know cases yet
            make = f"{n}::{self.safe(k)} {{ {', '.join(f'{self.safe(f)}: ::core::mem::zeroed()' for f, _, _ in fs)} }}"
            at = lambda f: f"(match &__x {{ {n}::{self.safe(k)} {{ {self.safe(f)}: __y, .. }} => (__y as *const _ as *const u8).offset_from(&__x as *const _ as *const u8), _ => -1 }})"
            self.L.append(f"const _: () = unsafe {{ let __x = {make}; assert!(*(&__x as *const _ as *const u32) == {i}{''.join(f' && {at(f)} == {a}' for f, _, a in fs)}); }};")
        if shared:
            self.both.append(t)

    def free_of_cases(self, params):
        """The names of parameters. One that is called like a case of its type would be that case, in Rust, so it gets a `_`, and then `None_` has to be `None__`."""
        cases, out = {"Some", "None", "Ok", "Err", *(k for _, _, t in params if isinstance(t, tuple) and t[0] == "enum" for k, _ in self.g.cases(t))}, []
        for _, n, _ in params:
            more = max((len(k) - len(k.rstrip("_")) + 1 for k in cases if k.rstrip("_") == n.rstrip("_")), default=0)
            out.append(self.safe(n + "_" * more))
        return out

    def signature(self, d):
        """For each parameter: its name, its type, and what goes through for it, each with its type."""
        called, out = self.free_of_cases(self.g.params(d)), []
        names = set(called)
        for (mode, _, t), n in zip(self.g.params(d), called):
            by, extern = self.g.small(t) and not loan(t) and mode == "read", d[0] == "extern"
            ty, ptr = self.name(t, mode == "shared", not by), "*mut " if mode == "edit" else "*const "
            if not loan(t):
                out.append((n, ty if by else ("&mut " if mode == "edit" else "&") + ty, [(n, ty if by else ptr + ty, n)]))
                continue
            long = next(x for i in range(len(names) + 1) if (x := f"n_{n.removeprefix('r#')}{'_' * i}") not in names)
            names.add(long)
            out.append((n, ("&mut " if mode == "edit" else "&") + ty, [(n, ptr + ty[1:-1], f"{n}.as_{'mut_' * (mode == 'edit')}ptr()"), (long, "u32" if extern else "::core::primitive::usize", f"{n}.len()")]))
        gives = self.gives(d)
        return out, f" -> {self.name(gives)}" if gives else ""

    def door(self, d):
        takes, gives = self.signature(d)
        n, raw = self.safe(d[2]), [x for _, _, xs in takes for x in xs]
        self.L += [*self.told(d), f"#[inline(always)] pub fn {n}({', '.join(f'{a}: {t}' for a, t, _ in takes)}){gives} {{ unsafe {{ __c::{n}({', '.join(x for *_, x in raw)}) }} }}"]
        return f"    #[link_name = \"{d[2]}\"] pub fn {n}({', '.join(f'{a}: {t}' for a, t, _ in raw)}){gives};"

    def asked(self, d):
        """The other way round. S may lend words that begin anywhere, and an empty list is a null."""
        takes, gives = self.signature(d)
        n, there = self.safe(d[2]), "super::super::" + self.safe(d[2])
        give = [(f"__some{'_mut' * (t[:4] == '&mut')}({xs[0][0]}, {xs[1][0]})" if len(xs) > 1 else f"__one{'_mut' * (t[:4] == '&mut')}({xs[0][0]})" if t[0] == "&" else a) for a, t, xs in takes]
        self.L += [f"const _: fn({', '.join(t for _, t, _ in takes)}){gives} = {there};       // {self.g.where(d[1])} asks for this",
                   f"#[unsafe(export_name = \"{d[2]}\")] unsafe extern \"C\" fn {n}({', '.join(f'{a}: {t}' for _, _, xs in takes for a, t, _ in xs)}){gives} {{ unsafe {{ {there}({', '.join(give)}) }} }}"]

    def whole(self, name):
        for t in self.both:
            if (t, False, False) in self.done:
                n, own = self.name(t, True), self.name(t)
                self.L.append(f"impl {n} {{ /// Lend what nobody else has to several threads.\n    pub fn of(x: &mut {own}) -> &Self {{ unsafe {{ &*(x as *mut {own}).cast() }} }} }}")
        here = {p.stem for p in self.tool.objects(self.path)}
        doors = [self.door(d) for d in self.doors]
        asked = [d for d in self.externs if Path(self.g.files[d[1] >> 16]).stem not in here]
        self.L += [f"// {d[2]} is in {Path(self.g.files[d[1] >> 16]).stem}.c" for d in self.externs if d not in asked]
        for d in asked:
            self.asked(d)
        if asked:
            for mut, ptr, how in ("", "*const ", ""), ("_mut", "*mut ", "mut "):
                # where they begin, the program has asked before it lends them
                self.L += [f"unsafe fn __one{mut}<'a, T>(p: {ptr}T) -> &'a {how}T {{ unsafe {{ &{how}*p }} }}",
                           f"unsafe fn __some{mut}<'a, T>(p: {ptr}T, n: u32) -> &'a {how}[T] {{ if n == 0 {{ return &{how}[]; }} unsafe {{ ::core::slice::from_raw_parts{mut}(p, n as ::core::primitive::usize) }} }}"]
        return "\n".join([f"// What {self.path.name} has for Rust. `laser.py build` wrote this. Say `mod {Path(name).stem};`, and link with the library.", "pub use __s::*;",
                          "#[allow(unsafe_code, unused, nonstandard_style, improper_ctypes, improper_ctypes_definitions, clippy::all)] #[rustfmt::skip]", "mod __s {", *self.L,
                          "mod __c { use super::*; unsafe extern \"C\" {", *doors, "} }", "}"]) + "\n"


BEFORE = [""]                                               # `--names S_`: this stands before each type and constant in a header, because C has one place for all names


class C(Side):
    words = CPP

    def __init__(self, *a):
        self.words, self.cased, self.said_so, self.macros = CPP, {}, set(), {}
        super().__init__(*a)

    def name(self, t, place=False):
        if not isinstance(t, tuple):
            return C_NAMES[t]
        name = Rust.name(self, t, False, place)
        return name if t[0] in ("array", "loan") else BEFORE[0] + name

    def of(self, t, n, place=True, parts=()):
        """A declaration in C: what it is stands around the name. In C++ one of the `parts` beside it hides a type with the same name, unless that is said in another way."""
        if isinstance(t, tuple) and t[0] == "array":
            return self.of(t[1], f"{n}[{t[2]}]", True, parts)
        c = self.name(t, place)
        return f"{c if c not in parts else f'struct {c}' if not self.g.flat(t) or self.odd[t] else self.word_of(t)} {n}"

    def word_of(self, t):
        return f"uint{8 * layout(self.g, t)[0]}_t"

    def constant(self, name, t, v):
        said = f"{v}{'u' * (v >= 0)}{'ll' * (not -1 << 31 <= v < 1 << 32)}" if v > -1 << 63 else f"({v + 1}ll - 1)"      # C has no such number, only a minus in front of one that is too large
        self.L.append(f"enum {{ {BEFORE[0] + self.safe(name)} = {said} }};")

    def names_of(self, t, n):
        """The names of the cases, which C has beside everything else."""
        out = [f"{n}_{k}" for k, _ in self.g.cases(t)]
        for x in out:
            if x in self.cased or self.g.decls.get(x[len(BEFORE[0]):], " ")[0] in ("struct", "enum", "const"):
                raise Wrong(self.g.decls[t[1]][1], f"in C, {x} is a case of {t[1]} and something else too, so one of them needs another name")
        self.cased.update(dict.fromkeys(out, t[1]))
        return out

    def cases(self, t, place):
        n = self.name(t, place)
        word_ = self.word_of(t)
        if place and self.odd[t]:                           # a type of its own, so that nobody takes one for the other
            names = self.names_of(t, n)
            self.macros.update(dict.fromkeys(names, self.g.decls[t[1]][1]))
            self.L += [f"typedef struct {n} {{ {word_} at; }} {n};", *(f"#define {k} (({n}){{{i}u}})" for i, k in enumerate(names))]
        else:
            self.L += [*self.told(self.g.decls[t[1]]), f"typedef {'uint32_t' if self.odd[t] else word_} {n};", f"enum {{ {', '.join(f'{k} = {i}u' for k, i in zip(self.names_of(t, n), self.g.numbers(t)))} }};"]

    def handle(self, t, n, many, to, end):
        self.L += [*(self.told(self.g.decls[t[1]]) if t[0] != "list" else []), f"typedef struct {n} {{ uint{8 * to}_t own[{many}]; }} {n};       // zeros at first",
                   'static_assert(sizeof(void *) == 8, "lists have 16 bytes only where a pointer has 8");']
        self.L += [f"void {end}({n} *) __from_s({end});" if outward(self.g, end) != end else f"void {end}({n} *);"] * (end in self.g.finals)

    def record(self, t, d, size, to, rows, packed, shared):
        n = self.name(t)
        if (t, not shared, False) in self.done:             # C has one type for both
            return
        said = {self.safe(x) for k, fs in (rows if d[0] == "enum" else [("", rows)]) for x in [k, *(f for f, _, _ in fs)]}
        parts = lambda fs: " ".join(f"{self.of(x, self.safe(f), parts=said)};" for f, x, _ in fs)
        inside = parts(rows) if d[0] == "struct" else f"uint32_t is; union {{ {' '.join(f'struct {{ {parts(fs)} }} {self.safe(k)};' for k, fs in rows if fs)} }} as;"
        self.L += [*self.told(d), f"typedef struct {'__attribute__((packed)) ' * packed}{n} {{ {inside} }} {n};"]
        if d[0] == "enum":
            self.L.append(f"enum {{ {', '.join(self.names_of(t, n))} }};")
        ways = [(self.safe(f), at) for f, _, at in rows] if d[0] == "struct" else [(f"as.{self.safe(k)}.{self.safe(f)}", at) for k, fs in rows for f, _, at in fs]
        self.L.append(f"static_assert({' && '.join([f'sizeof({n}) == {size}', *(f'offsetof({n}, {w}) == {at}' for w, at in ways)])}, \"{n} is not what S has\");")

    def door(self, d):
        g, out = self.g, []
        safe = lambda n: n + "_" if n.rstrip("_") in g.decls else self.safe(n)
        names, called = set(), []
        for _, n, _ in g.params(d):
            n = next(x for i in range(len(names) + len(self.types) + 1) if (x := safe(n) + "_" * i) not in names | self.types)      # a parameter hides the type that is called like it from those behind it
            names.add(n)
            called.append(n)
        for (mode, _, t), n in zip(g.params(d), called):
            fixed = "const " * (mode == "read")
            if loan(t):
                long = next(x for i in range(len(names) + len(self.types) + 1) if (x := f"n_{n}{'_' * i}") not in names | self.types)
                names.add(long)
                out += [fixed + self.of(t[1], f"(*{n})" if t[1][0] == "array" else f"*{n}"), f"{'uint32_t' if d[0] == 'extern' else 'size_t'} {long}"]
            elif g.small(t) and mode == "read":
                out.append(self.of(t, n, False))
            else:
                out.append(fixed + (self.of(t[1], f"{n}[{t[2] if d[0] == 'extern' else f'__least({t[2]})'}]") if t[0] == "array" else self.of(t, f"*{n}")))      # then C warns whoever has less than that
        gives, n = self.gives(d), self.safe(d[2])
        while n in self.taken or n in self.said_so or n != d[2] and n in g.decls and self.safe(n) == n:       # `class_` gets another name too
            n += "_"
        self.said_so.add(n)                                 # the .c says the linker's name in the same way. Without that, LTO takes the two for different functions
        self.L += [*self.told(d), f"{self.name(gives) if gives else 'void'} {n}({', '.join(out) or 'void'}){f' __from_s({d[2]})' if n != d[2] or d[0] != 'extern' and not plain(n) else ''};"]

    def there_twice(self):
        """With `--names S_` each constant and type is in here, and two that are called the same have their file in front. Whoever says `S_LOW` nevertheless hears where they are, from Clang and from GCC since version 12."""
        g, both, out, here = self.g, {}, [], set(re.findall(r"\w+", " ".join(self.L)))
        for n in g.order if BEFORE[0] else ():
            if n in g.plan.outer and BEFORE[0] + n in here:
                both.setdefault(g.plan.outer[n], []).append(n)
        for w, those in both.items():
            if len(those) > 1 and not any(n in g.plan.first.inside for n in those):      # what the first file has is called so: see `outward` in generic.py
                why = f'__attribute__((unavailable("{w} is at {" and at ".join(g.where(g.decls[n][1]) for n in those)}, so here they are {" and ".join(BEFORE[0] + n for n in those)}")))'
                out.append(f"enum {{ {BEFORE[0]}{w} {why} }};" if g.decls[those[0]][0] == "const" else f"typedef char {BEFORE[0]}{w} {why};")
        return ["#ifdef __has_attribute", "#if __has_attribute(unavailable)", *out, "#endif", "#endif"] if out else []

    def whole(self, name):
        self.types = {x for line in self.L for x in re.findall(r"(\w+);", re.sub(r"\{.*\}|//.*", "", line)) if line.startswith("typedef")}
        ends = {m[1] for line in self.L if (m := re.match(r"void (\w+)\(", line))}
        self.taken = {*self.cased, *self.types, *(m[1] for line in self.L if (m := re.match(r"enum \{ (\w+) = ", line)))}
        for x in sorted(self.cased.keys() & (self.types | ends)):       # names that nobody in the program has given to something
            raise Wrong(self.g.decls[self.cased[x]][1], f"in C, {x} is a case of {self.cased[x]}, and {f'what ends a {x[4:]}' if x in ends else 'some list'} is called that too, so the case needs another name")
        for d in self.doors + self.externs:
            self.door(d)
        self.L += self.there_twice()
        for x in self.L:                                    # a macro takes the place of every word that is written like it
            if x[:1] != "#" and (odd := self.macros.keys() & set(re.findall(r"\w+", re.sub(r"//.*|/\*.*?\*/|\"[^\"]*\"", "", x)))):
                raise Wrong(self.macros[min(odd)], f"in C, {min(odd)} is how a case looks in memory, and something else is called that too. One of them needs another name")
        return "\n".join([f"// What {self.path.name} has for C and C++. `laser.py build` wrote this. A .c with an `extern fn` in it includes this too, and then C looks if it is the right one.", "#pragma once",
                          "#include <assert.h>", "#include <stdbool.h>", "#include <stddef.h>", "#include <stdint.h>", "#ifdef __cplusplus", 'extern "C" {', "#endif",
                          *["#ifdef __cplusplus", "#define __least(n) n", "#else", "#define __least(n) static n", "#endif"] * any("__least(" in x for x in self.L),
                          *["#define __from_s1(x) #x", "#define __from_s2(x) __from_s1(x)", "#define __from_s(name) __asm__(__from_s2(__USER_LABEL_PREFIX__) #name)"] * any("__from_s(" in x for x in self.L),
                          *self.L, "#ifdef __cplusplus", "}", "#endif"]) + "\n"


def bind(tool, path, out):
    try:
        side = Rust.__new__(Rust) if out.suffix == ".rs" else C.__new__(C)
        side.__init__(tool, path)
        text = outward(side.g, side.whole(out.name), side.safe, BEFORE[0] if out.suffix == ".h" else "")
    except Wrong as e:
        raise tool.Mistakes(tool.said(f"{side.g.where(e.at)}: {e.what}"))
    side.verified()
    out.write_text(text)
    for x in dict.fromkeys(side.notes):
        print(tool.said(x), file=tool.sys.stderr)
    return 0
