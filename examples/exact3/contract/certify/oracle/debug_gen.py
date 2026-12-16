#!/usr/bin/env python3
"""Generate the Debug schema K reads and the tape the adapter writes.

certify's cache key hashes `format!("{:?}")` of a Component and of a
PropertyDecl. Every type those reach derives Debug except Span, whose
manual impl prints four fields. This script reads the pinned syntax crate
and writes two files from the same parse:

  debug_schema.lsrk          type, variant and field names and shapes;
  oracle/adapter/tape.inc     field values in declaration order, nothing else;
  oracle/arb.rs              seeded values of every type for the oracle.

K renders the text from the schema (debug.lsrk). The adapter never chooses
a name, a separator, an escape or a number format.

usage: debug_gen.py RUST_SYNTAX_SRC [--check]
"""
import re
import sys
from pathlib import Path

ROOTS = ['Component', 'PropertyDecl']
# Leaf tags shared with debug.lsrk.
LEAF = {'String': 1, 'f64': 2, 'u32': 3, 'std::num::NonZeroU32': 3,
        'NonZeroU32': 3, 'usize': 4, 'bool': 5, 'Span': 6}
VEC, OPT, TUPLE, STRUCT, ENUM = 7, 8, 9, 10, 11
UNIT, POS, NAMED = 0, 1, 2


def fail(msg):
    sys.exit('debug_gen: ' + msg)


def strip(s):
    s = re.sub(r'//[^\n]*', '', s)
    return re.sub(r'#\[[^\]]*\]', '', s)


def split_top(s):
    out, depth, cur = [], 0, ''
    for ch in s:
        if ch in '<([{':
            depth += 1
        if ch in '>)]}':
            depth -= 1
        if ch == ',' and depth == 0:
            out.append(cur.strip())
            cur = ''
        else:
            cur += ch
    if cur.strip():
        out.append(cur.strip())
    return out


def fields(body):
    out = []
    for part in split_top(body):
        part = re.sub(r'^pub(\([^)]*\))?\s+', '', part)
        name, ty = part.split(':', 1)
        if name.strip().startswith('r#'):
            fail('raw identifier ' + name)
        out.append((name.strip(), ty.strip()))
    return out


def module(src, f):
    """Public path of a type defined in file f, given the crate's re-exports."""
    rel = f.relative_to(src)
    if rel.parts[0] in ('lib.rs', 'ast.rs', 'ast'):
        return 'contract_syntax::'
    if len(rel.parts) != 1:
        return None  # not re-exported here; fail if reached
    return 'contract_syntax::' + rel.stem + '::'


def parse(src):
    defs, manual, paths = {}, set(), {}
    for f in sorted(src.rglob('*.rs')):
        s = f.read_text()
        for m in re.finditer(r'impl\s+(?:std::)?(?:fmt::)?Debug\s+for\s+(\w+)', s):
            manual.add(m.group(1))
        for m in re.finditer(r'((?:#\[[^\]]*\]\s*|///[^\n]*\n\s*)*)pub (struct|enum) (\w+)\s*(\{|\(|;)', s):
            attrs, kind, name, op = m.groups()
            if name in defs:
                defs[name] = None  # ambiguous; fail if reached
                continue
            derived = re.search(r'derive\([^)]*\bDebug\b', attrs) is not None
            paths[name] = module(src, f)
            if op == ';':
                defs[name] = (kind, 'unit', [], derived)
                continue
            close = '}' if op == '{' else ')'
            depth, i = 0, m.end() - 1
            while True:
                if s[i] == op:
                    depth += 1
                elif s[i] == close:
                    depth -= 1
                    if depth == 0:
                        break
                i += 1
            body = strip(s[m.end():i])
            if kind == 'struct':
                if op == '{':
                    defs[name] = (kind, 'named', fields(body), derived)
                else:
                    defs[name] = (kind, 'tuple', [re.sub(r'^pub\s+', '', p) for p in split_top(body)], derived)
                continue
            variants = []
            for part in split_top(body):
                vm = re.match(r'(\w+)\s*(.*)$', part, re.S)
                if not vm:
                    variants = None  # macro-generated; fail if reached
                    break
                vn, rest = vm.group(1), re.sub(r'^=\s*\d+', '', vm.group(2).strip()).strip()
                if not rest:
                    variants.append((vn, UNIT, []))
                elif rest[0] == '(':
                    variants.append((vn, POS, split_top(rest[1:-1])))
                else:
                    variants.append((vn, NAMED, fields(rest[1:-1])))
            defs[name] = (kind, 'enum', variants, derived)
    return defs, manual, paths


class Schema:
    def __init__(self, defs, manual, paths):
        self.defs, self.manual, self.paths = defs, manual, paths
        self.words, self.names, self.name_at = [], bytearray(), {}
        self.types, self.order, self.pending = {}, [], []

    def name(self, s):
        if s not in self.name_at:
            if len(s) > 255:
                fail('long name ' + s)
            self.name_at[s] = len(self.names) << 8 | len(s)
            self.names += s.encode()
        return self.name_at[s]

    def emit(self, *ws):
        at = len(self.words)
        self.words.extend(ws)
        return at

    def ref(self, ty):
        """Return the word offset describing a Rust type expression."""
        ty = ty.strip()
        if ty in LEAF:
            return self.emit(LEAF[ty])
        m = re.fullmatch(r'(?:std::boxed::)?Box<(.*)>', ty, re.S)
        if m:
            return self.ref(m.group(1))
        m = re.fullmatch(r'(?:std::vec::)?Vec<(.*)>', ty, re.S)
        if m:
            at = self.emit(VEC, 0)
            self.words[at + 1] = self.ref(m.group(1))
            return at
        m = re.fullmatch(r'Option<(.*)>', ty, re.S)
        if m:
            at = self.emit(OPT, 0)
            self.words[at + 1] = self.ref(m.group(1))
            return at
        if ty.startswith('('):
            parts = split_top(ty[1:-1])
            if len(parts) < 2:
                fail('tuple arity ' + ty)
            at = self.emit(TUPLE, len(parts), *[0] * len(parts))
            for j, p in enumerate(parts):
                self.words[at + 2 + j] = self.ref(p)
            return at
        name = ty.rsplit('::', 1)[-1]
        if not re.fullmatch(r'[A-Z]\w*', name):
            fail('unsupported type ' + ty)
        return self.typedef(name)

    def typedef(self, name):
        if name in self.types:
            return self.types[name]
        d = self.defs.get(name)
        if d is None:
            fail('unknown or ambiguous type ' + name)
        kind, shape, body, derived = d
        if not derived or name in self.manual:
            fail(name + ' does not derive Debug')
        if shape == 'named':
            at = self.emit(STRUCT, self.name(name), len(body), *[0] * (2 * len(body)))
            self.types[name] = at
            self.order.append(name)
            for j, (fname, fty) in enumerate(body):
                self.words[at + 3 + 2 * j] = self.name(fname)
                self.words[at + 4 + 2 * j] = self.ref(fty)
            return at
        if shape != 'enum' or body is None:
            fail('unsupported shape of ' + name)
        at = self.emit(ENUM, len(body), *[0] * len(body))
        self.types[name] = at
        self.order.append(name)
        for j, (vn, vs, fl) in enumerate(body):
            n = len(fl)
            # debug.lsrk prints such a variant as its bare name, like the
            # derive; no vector reaches that branch while none exists.
            if vs == NAMED and n == 0:
                fail(f'{name}::{vn} has named fields but none; add a vector for it')
            v = self.emit(vs, self.name(vn), n, *[0] * ((2 if vs == NAMED else 1) * n))
            self.words[at + 2 + j] = v
            for k, f in enumerate(fl):
                if vs == NAMED:
                    self.words[v + 3 + 2 * k] = self.name(f[0])
                    self.words[v + 4 + 2 * k] = self.ref(f[1])
                else:
                    self.words[v + 3 + k] = self.ref(f)
        return at


def kbytes(data):
    return 'b"' + ''.join('\\x%02x' % b for b in data) + '"'


def tape_rs(schema):
    out = ['// Generated by oracle/debug_gen.py from the pinned syntax crate. Do not edit.',
           '// Writes field values in declaration order for debug.lsrk; K owns',
           '// every name, separator, escape and number format of the Debug text.']
    for name in schema.order:
        kind, shape, body, _ = schema.defs[name]
        if schema.paths.get(name) is None:
            fail('no public path for ' + name)
        path = schema.paths[name] + name
        out.append(f'impl Put for {path} {{')
        out.append('    fn put(&self, w: &mut Vec<u8>) {')
        if shape == 'named':
            for fname, _ in body:
                out.append(f'        self.{fname}.put(w);')
        else:
            out.append('        match self {')
            for j, (vn, vs, fl) in enumerate(body):
                if vs == UNIT:
                    out.append(f'            {path}::{vn} => put_word(w, {j}),')
                    continue
                if vs == POS:
                    binds = [f'a{k}' for k in range(len(fl))]
                    pat = f'{path}::{vn}({", ".join(binds)})'
                else:
                    binds = [f for f, _ in fl]
                    pat = f'{path}::{vn} {{ {", ".join(binds)} }}'
                out.append(f'            {pat} => {{')
                out.append(f'                put_word(w, {j});')
                for b in binds:
                    out.append(f'                {b}.put(w);')
                out.append('            }')
            out.append('        }')
        out.append('    }')
        out.append('}')
    return '\n'.join(out) + '\n'


ARB_PRELUDE = r"""// Generated by oracle/debug_gen.py from the pinned syntax crate. Do not edit.
// Seeded values of every type reachable from Component and PropertyDecl, so
// the Debug comparison reaches every variant and field (R11). Beyond depth
// max, a Vec is empty, an Option is None and an enum takes a variant of
// least height, so every value is finite.
pub struct ArbRng {
    s: u64,
    pub max: u32,
}
impl ArbRng {
    pub fn new(seed: u64, max: u32) -> Self {
        Self { s: seed, max }
    }
    fn next(&mut self) -> u64 {
        self.s = self.s.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.s;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}
pub trait Arb: Sized {
    fn arb(g: &mut ArbRng, d: u32) -> Self;
}
// Each side of every guard in cc_f64: NaN with either sign and payload,
// both infinities and zeros, subnormals, 1e-4 and 1e16 with neighbours,
// one and many digits, integers just past 2^53, the smallest two normal
// powers of two (the narrow lower gap starts at the second) and exact ties
// between two shortest candidates, which Rust rounds up.
pub fn arb_floats() -> Vec<f64> {
    let near = |x: f64| [f64::from_bits(x.to_bits() - 1), x, f64::from_bits(x.to_bits() + 1)];
    let mut v = vec![
        0.0, -0.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN, -f64::NAN,
        f64::from_bits(0x7ff0_0000_0000_0001), f64::from_bits(0xfff0_0000_0000_0001),
        f64::from_bits(1), f64::from_bits(0x8000_0000_0000_0001), f64::from_bits(0x000f_ffff_ffff_ffff),
        f64::MIN_POSITIVE, f64::MAX, f64::MIN, f64::EPSILON, 1.0, -1.0, 0.1, 0.5, 1.5, 2.5, 0.3, 123.456,
        1e-5, 2.5e-5, 1e-7, 1e15, 1e20, 1.5e20, 1e21, 1e22, 1e23, 9007199254740993.0, 12345678901234567890.0,
        0.001, 0.0001234, 100.0, 1e300, -1e-300, 4.35, 5e-324, 1.7976931348623157e308,
        1125899906842624.25, -1125899906842625.25, 1125899906842624.75,
    ];
    for x in [1e-4, 1e16, 1.0, 0.1, 1e15, 9007199254740992.0, f64::MIN_POSITIVE, 2.0 * f64::MIN_POSITIVE] {
        v.extend(near(x));
        v.extend(near(-x));
    }
    v
}
impl Arb for f64 {
    fn arb(g: &mut ArbRng, _: u32) -> Self {
        match g.below(4) {
            0 => f64::from_bits(g.next()),
            1 => (g.below(2001) as f64 - 1000.0) / [1.0, 2.0, 10.0, 100.0, 1000.0][g.below(5)],
            _ => {
                let v = arb_floats();
                v[g.below(v.len())]
            }
        }
    }
}
const ARB_TEXT: [&str; 26] = [
    "", "a", "name", "x1", "\0", "\t\n\r", "\"q\"", "\\", "\x01\x1f\x7f", "'", "é", "\u{300}", "a\u{300}b",
    "\u{200b}", "\u{ad}", "\u{85}", "\u{a0}", "\u{2028}", "\u{fffd}", "\u{feff}", "😀", "\u{e000}",
    "\u{10ffff}", "ß日本", "\u{1f3fb}", "\u{e01ef}",
];
impl Arb for String {
    fn arb(g: &mut ArbRng, _: u32) -> Self {
        if g.below(3) != 0 {
            return ARB_TEXT[g.below(ARB_TEXT.len())].to_string();
        }
        let ranges = [(0, 0x80), (0x80, 0x800), (0x300, 0x370), (0x800, 0x1_0000), (0x1_0000, 0x11_0000)];
        (0..g.below(7))
            .filter_map(|_| {
                let (lo, hi) = ranges[g.below(ranges.len())];
                char::from_u32(lo + g.below((hi - lo) as usize) as u32)
            })
            .collect()
    }
}
impl Arb for u32 {
    fn arb(g: &mut ArbRng, _: u32) -> Self {
        [0, 1, 9, 10, u32::MAX, g.next() as u32, g.below(100) as u32][g.below(7)]
    }
}
impl Arb for std::num::NonZeroU32 {
    fn arb(g: &mut ArbRng, d: u32) -> Self {
        std::num::NonZeroU32::new(u32::arb(g, d).max(1)).unwrap()
    }
}
impl Arb for usize {
    fn arb(g: &mut ArbRng, _: u32) -> Self {
        let x = [0, 1, 10, u32::MAX as u64, 1 << 32, u64::MAX, g.next(), g.below(100) as u64][g.below(8)];
        x as usize
    }
}
impl Arb for bool {
    fn arb(g: &mut ArbRng, _: u32) -> Self {
        g.below(2) == 1
    }
}
impl Arb for contract_syntax::Span {
    fn arb(g: &mut ArbRng, d: u32) -> Self {
        contract_syntax::Span::at(u32::arb(g, d), u32::arb(g, d), u32::arb(g, d), u32::arb(g, d))
    }
}
impl<T: Arb> Arb for Vec<T> {
    fn arb(g: &mut ArbRng, d: u32) -> Self {
        let n = if d >= g.max { 0 } else { g.below(4) };
        (0..n).map(|_| T::arb(g, d + 1)).collect()
    }
}
impl<T: Arb> Arb for Option<T> {
    fn arb(g: &mut ArbRng, d: u32) -> Self {
        (d < g.max && g.below(2) == 1).then(|| T::arb(g, d + 1))
    }
}
impl<T: Arb> Arb for Box<T> {
    fn arb(g: &mut ArbRng, d: u32) -> Self {
        Box::new(T::arb(g, d))
    }
}
impl<A: Arb, B: Arb> Arb for (A, B) {
    fn arb(g: &mut ArbRng, d: u32) -> Self {
        (A::arb(g, d), B::arb(g, d))
    }
}
impl<A: Arb, B: Arb, C: Arb> Arb for (A, B, C) {
    fn arb(g: &mut ArbRng, d: u32) -> Self {
        (A::arb(g, d), B::arb(g, d), C::arb(g, d))
    }
}
"""


def heights(schema):
    """Least nesting height of each type when Vecs are empty and Options None."""
    inf = float('inf')
    h = {n: inf for n in schema.order}

    def of(ty):
        ty = ty.strip()
        if ty in LEAF or re.fullmatch(r'(?:std::vec::)?Vec<.*>|Option<.*>', ty, re.S):
            return 0
        m = re.fullmatch(r'(?:std::boxed::)?Box<(.*)>', ty, re.S)
        if m:
            return of(m.group(1))
        if ty.startswith('('):
            return max(of(p) for p in split_top(ty[1:-1]))
        return h[ty.rsplit('::', 1)[-1]]

    def variant(fl, named):
        return 1 + max([of(f[1] if named else f) for f in fl], default=0)

    changed = True
    while changed:
        changed = False
        for n in schema.order:
            _, shape, body, _ = schema.defs[n]
            if shape == 'named':
                v = 1 + max([of(t) for _, t in body], default=0)
            else:
                v = min(variant(fl, vs == NAMED) for _, vs, fl in body)
            if v < h[n]:
                h[n], changed = v, True
    return h, of, variant


def arb_rs(schema):
    h, of, variant = heights(schema)
    out = [ARB_PRELUDE]
    for name in schema.order:
        if h[name] == float('inf'):
            fail('no finite value of ' + name)
        _, shape, body, _ = schema.defs[name]
        path = schema.paths[name] + name
        out.append(f'impl Arb for {path} {{')
        out.append('    fn arb(g: &mut ArbRng, d: u32) -> Self {')
        if shape == 'named':
            out.append('        Self {')
            for f, _ in body:
                out.append(f'            {f}: Arb::arb(g, d + 1),')
            out.append('        }')
        else:
            least = [j for j, (_, vs, fl) in enumerate(body) if variant(fl, vs == NAMED) == h[name]]
            out.append(f'        let v = if d >= g.max {{ {least}[g.below({len(least)})] }} else {{ g.below({len(body)}) }};')
            out.append('        match v {')
            for j, (vn, vs, fl) in enumerate(body):
                if vs == UNIT:
                    out.append(f'            {j} => Self::{vn},')
                elif vs == POS:
                    args = ', '.join('Arb::arb(g, d + 1)' for _ in fl)
                    out.append(f'            {j} => Self::{vn}({args}),')
                else:
                    args = ', '.join(f'{f}: Arb::arb(g, d + 1)' for f, _ in fl)
                    out.append(f'            {j} => Self::{vn} {{ {args} }},')
            out.append('            _ => unreachable!(),')
            out.append('        }')
        out.append('    }')
        out.append('}')
    return '\n'.join(out) + '\n'


def schema_k(schema):
    words = b''.join(w.to_bytes(4, 'little') for w in schema.words)
    lines = ['// Generated by oracle/debug_gen.py from the pinned syntax crate. Do not edit.',
             '// Words: leaf tags 1 String, 2 f64, 3 u32, 4 usize, 5 bool, 6 Span;',
             '// [7 inner] Vec; [8 inner] Option; [9 n refs] tuple; [10 name n',
             '// (field ref)*] struct; [11 n variants] enum; a variant is [shape',
             '// name n refs] with shape 0 unit, 1 tuple, 2 named fields as (field ref).',
             '// A name word is byte offset << 8 | length in cc_DEBUG_NAMES.']
    for r in ROOTS:
        lines.append(f'const cc_DEBUG_{r.upper()}: u32={schema.types[r]}')
    lines.append(f'const cc_DEBUG_NAMES: Slice[u8]={kbytes(bytes(schema.names))}')
    lines.append(f'const cc_DEBUG_SCHEMA: Slice[u8]={kbytes(words)}')
    return '\n'.join(lines) + '\n'


def main():
    if len(sys.argv) not in (2, 3) or (len(sys.argv) == 3 and sys.argv[2] != '--check'):
        fail(__doc__)
    defs, manual, paths = parse(Path(sys.argv[1]))
    if manual != {'Span'} or 'Span' not in defs:
        fail('manual Debug impls changed: ' + ', '.join(sorted(manual)))
    schema = Schema(defs, manual, paths)
    for r in ROOTS:
        schema.typedef(r)
    here = Path(__file__).resolve().parent
    outputs = {here.parent / 'debug_schema.lsrk': schema_k(schema),
               here / 'adapter' / 'tape.inc': tape_rs(schema),
               here / 'arb.rs': arb_rs(schema)}
    stale = []
    for path, text in outputs.items():
        if len(sys.argv) == 3:
            if not path.exists() or path.read_text() != text:
                stale.append(path.name)
        else:
            path.write_text(text)
    if stale:
        fail('stale generated file(s): ' + ', '.join(stale))
    print(f'{len(schema.order)} types, {len(schema.words)} schema words, {len(schema.names)} name bytes')


if __name__ == '__main__':
    main()
