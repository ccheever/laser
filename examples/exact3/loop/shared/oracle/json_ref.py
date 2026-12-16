"""The Rust reference and the K schemas for shared/json_read.lsrk.

Copies the record types read_json (loop/src/lib.rs) reads unchanged out of
the pinned tree, with their derives and serde attributes, and parses
their fields once to write both sides of the comparison:

  * WORK/json_ref, a Cargo package linking those types against the serde
    and serde_json the tree locks (its Cargo.lock, offline). Its main
    reads lines "TYPE HEX" and prints, per line, "OK CANON" for what
    serde_json::from_slice::<TYPE> returns or "ERR HEX" for its error's
    Display. CANON writes a value without loss: bool and integers in
    decimal, f64 as f<bits in hex>, String as s<bytes in hex>, None as
    null and Some(x) as ?x, Vec as [..], tuples as (..), structs as <..>
    in field order and maps as {k:v,..} in key order.
  * WORK/schemas.json: the K schema words, the names bytes and each
    root type's index, as shared/json_read.lsrk reads them, and
    WORK/write-schemas.json, the same words with the serializer's flags
    that shared/json_write.lsrk reads (bit 2, skip_serializing_if).
  * With the argument write, main prints instead "OK HEX HEX" for a
    value serde_json reads: serde_json::to_string of it, then of
    serde_json::to_value of it (Value's sorted keys), or "ERR" when it
    refuses the document.

    python3 oracle/json_ref.py WORK    builds the reference, prints its path

A field attribute or type this does not model stops the script, so a
change in the Rust surfaces here rather than as a silent difference.
"""
import json
import os
import re
import subprocess
import sys
from pathlib import Path

work = Path(sys.argv[1])
tree = Path(os.environ['RUST_TREE'])
src = tree / 'loop/src'

# The roots: each type read_json reads in the crate, with its caller.
ROOTS = {
    'Holder': 'lease.rs',                     # lease.rs: read_json::<Holder>
    'Receipt': 'gate.rs',                     # gate.rs: read_json::<Receipt>
    'Qualification': 'receipt.rs',            # gate.rs: read_json::<Qualification>
    'CheckReport': 'checks.rs',               # checks.rs, checks/file_cache.rs
}
# checks/declared.rs reads this map; it has no named type.
DECLARATIONS = 'std::collections::BTreeMap<String, Vec<(String, usize, String)>>'
# The structs and aliases the roots reach, by file.
NESTED = {
    'Key': 'receipt.rs', 'ToolDigests': 'receipt.rs', 'BudgetMiss': 'gate.rs', 'ProcessorConfirmation': 'gate.rs',
    'AppendLine': 'gate.rs', 'CheckFinding': 'checks.rs', 'BudgetDistribution': 'units.rs', 'Count': 'checks/exemptions.rs',
}


def item(source, header):
    """The item at header with its attributes and doc comments."""
    m = re.search(r'^[ \t]*' + header, source, re.M)
    assert m, header
    start = m.start()
    while True:
        prev = source.rindex('\n', 0, start - 1) + 1 if start > 0 else 0
        if prev < start and source[prev:start].lstrip().startswith(('///', '#[')):
            start = prev
        else:
            break
    if 'type ' in header:
        return source[start:source.index(';\n', start) + 1]
    depth = end = 0
    for end in range(source.index('{', m.end()), len(source)):
        depth += {'{': 1, '}': -1}.get(source[end], 0)
        if depth == 0:
            break
    return source[start:end + 1]


def rust_item(name, file):
    text = (src / file).read_text()
    for header in (rf'(?:pub(?:\([a-z]+\))? )?struct {name}\b', rf'(?:pub(?:\([a-z]+\))? )?type {name}\b'):
        if re.search(r'^[ \t]*' + header, text, re.M):
            return item(text, header)
    raise SystemExit(f'{name} is not in {file}')


def strip_paths(text):
    """The crate's own paths, which name types this file defines."""
    return re.sub(r'\bcrate::(?:[a-z_]+::)*', '', re.sub(r'\b(?:exemptions|units|gate|receipt|checks)::', '', text))


def parse_type(ty):
    """A Rust type as a tree: ('name', args)."""
    ty = re.sub(r'\bstd::(?:[a-z_]+::)*', '', strip_paths(ty.strip()))
    pos = 0

    def parse():
        nonlocal pos
        while ty[pos] == ' ':
            pos += 1
        if ty[pos] == '(':
            pos += 1
            items = []
            while True:
                while ty[pos] == ' ':
                    pos += 1
                if ty[pos] == ')':
                    pos += 1
                    return ('tuple', items)
                items.append(parse())
                while ty[pos] == ' ':
                    pos += 1
                if ty[pos] == ',':
                    pos += 1
        m = re.match(r'[A-Za-z_][A-Za-z0-9_]*', ty[pos:])
        assert m, ty
        name = m.group(0)
        pos += len(name)
        args = []
        if pos < len(ty) and ty[pos] == '<':
            pos += 1
            while True:
                args.append(parse())
                while ty[pos] == ' ':
                    pos += 1
                if ty[pos] == ',':
                    pos += 1
                    continue
                assert ty[pos] == '>', ty
                pos += 1
                break
        return (name, args)
    tree_ = parse()
    assert pos == len(ty), ty
    return tree_


def fields(text):
    """The fields of a struct item: (name, type, serde attributes)."""
    body = text[text.index('{', text.index('struct')) + 1:text.rindex('}')]
    out = []
    attrs = []
    for line in body.split('\n'):
        line = line.strip()
        if not line or line.startswith('//'):
            continue
        if line.startswith('#['):
            attrs.append(line)
            continue
        m = re.fullmatch(r'(?:pub(?:\([a-z]+\))? )?([a-z_][a-z0-9_]*): (.+),', line)
        assert m, line
        serde = {}
        for a in attrs:
            if a.startswith('#[serde('):
                for part in re.findall(r'([a-z_]+)(?: = "([^"]*)")?', a[len('#[serde('):-2]):
                    serde[part[0]] = part[1] or True
            elif not a.startswith('#[doc'):
                raise SystemExit(f'unmodelled attribute {a} on {m.group(1)}')
        out.append((m.group(1), m.group(2), serde))
        attrs = []
    return out


def container_attrs(text):
    head = text[:text.index('struct')]
    for a in re.findall(r'#\[serde\(([^]]*)\)\]', head):
        raise SystemExit(f'unmodelled container attribute serde({a})')


items = {}
for name, file in {**ROOTS, **NESTED}.items():
    items[name] = rust_item(name, file)

schema = []
names = bytearray()
name_at = {}
NONE = 0xffffffffffffffff


def name_span(text):
    if text not in name_at:
        b = text.encode()
        name_at[text] = (len(names) << 32) | len(b)
        names.extend(b)
    return name_at[text]


done = {}
INTEGERS = {'u8': (2, 8), 'u16': (2, 16), 'u32': (2, 32), 'u64': (2, 64), 'usize': (2, 64),
            'i8': (3, 8), 'i16': (3, 16), 'i32': (3, 32), 'i64': (3, 64), 'isize': (3, 64)}


def default_cell(t):
    name, args = t
    if name == 'Option':
        return NONE
    if name in INTEGERS or name in ('bool', 'f64', 'String', 'Vec', 'BTreeMap'):
        return 0
    if name in items and items[name].lstrip().startswith(('pub(crate) type', 'type', 'pub type')):
        return default_cell(alias(name))
    raise SystemExit(f'no default cell for {t}')


def alias(name):
    return parse_type(re.search(r'type \w+ = (.+);', items[name]).group(1))


def emit(t):
    """The schema index of type t, appending its descriptors."""
    key = repr(t)
    if key in done:
        return done[key]
    name, args = t
    at = len(schema)
    if name == 'bool':
        schema.append(1)
    elif name in INTEGERS:
        kind, bits = INTEGERS[name]
        schema.extend([kind | bits << 8, name_span(name)])
    elif name == 'f64':
        schema.append(4)
    elif name == 'String':
        schema.append(5)
    elif name in ('Option', 'Vec'):
        schema.extend([6 if name == 'Option' else 7, 0])
        done[key] = at
        schema[at + 1] = emit(args[0])
        return at
    elif name == 'BTreeMap':
        assert args[0] == ('String', []), t
        schema.extend([8, 0])
        done[key] = at
        schema[at + 1] = emit(args[1])
        return at
    elif name == 'tuple':
        schema.extend([9 | len(args) << 8] + [0] * len(args))
        done[key] = at
        for i, a in enumerate(args):
            schema[at + 1 + i] = emit(a)
        return at
    elif name in items and ' type ' in ' ' + items[name].split('=')[0]:
        at = emit(alias(name))
    elif name in items:
        container_attrs(items[name])
        fs = [(n, parse_type(ty), serde) for n, ty, serde in fields(items[name])]
        for n, ty, serde in fs:
            unknown = set(serde) - {'default', 'rename', 'skip_serializing_if'}
            if unknown or serde.get('default', True) is not True:
                raise SystemExit(f'{name}.{n}: unmodelled serde {serde}')
        schema.extend([10 | len(fs) << 8, name_span(name)])
        for n, ty, serde in fs:
            schema.extend([name_span(serde.get('rename', n)), 0, 0, 0])
        done[key] = at
        for i, (n, ty, serde) in enumerate(fs):
            f = at + 2 + 4 * i
            schema[f + 1] = emit(ty)
            schema[f + 2] = default_cell(ty) if 'default' in serde else 0
            schema[f + 3] = (1 if 'default' in serde else 0) | (2 if ty[0] == 'Option' else 0)
            if 'skip_serializing_if' in serde:
                # Each predicate the types use is emptiness of the field's
                # own kind: None, an empty Vec, false.
                SKIPS = {'Option::is_none': 'Option', 'Vec::is_empty': 'Vec', 'std::ops::Not::not': 'bool'}
                assert SKIPS.get(serde['skip_serializing_if']) == ty[0], (name, n, serde)
                skips[f + 3] = 4
        return at
    else:
        raise SystemExit(f'unmodelled type {t}')
    done[key] = at
    return at


skips = {}
roots = {name: emit((name, [])) for name in ROOTS}
roots['Declarations'] = emit(parse_type(DECLARATIONS))

# The Rust side: the items, a canonical writer per type, and main.
canon = ['''
trait Canon { fn canon(&self, o: &mut String); }
impl Canon for bool { fn canon(&self, o: &mut String) { o.push_str(if *self { "true" } else { "false" }) } }
macro_rules! decimal { ($($t:ty)*) => { $(impl Canon for $t { fn canon(&self, o: &mut String) { o.push_str(&self.to_string()) } })* } }
decimal!(u8 u16 u32 u64 usize i8 i16 i32 i64 isize);
impl Canon for f64 { fn canon(&self, o: &mut String) { o.push_str(&format!("f{:016x}", self.to_bits())) } }
impl Canon for String {
    fn canon(&self, o: &mut String) { o.push('s'); for b in self.bytes() { o.push_str(&format!("{b:02x}")) } }
}
impl<T: Canon> Canon for Option<T> {
    fn canon(&self, o: &mut String) { match self { None => o.push_str("null"), Some(x) => { o.push('?'); x.canon(o) } } }
}
impl<T: Canon> Canon for Vec<T> {
    fn canon(&self, o: &mut String) {
        o.push('[');
        for (i, x) in self.iter().enumerate() { if i > 0 { o.push(',') } x.canon(o) }
        o.push(']')
    }
}
impl<T: Canon> Canon for std::collections::BTreeMap<String, T> {
    fn canon(&self, o: &mut String) {
        o.push('{');
        for (i, (k, v)) in self.iter().enumerate() { if i > 0 { o.push(',') } k.canon(o); o.push(':'); v.canon(o) }
        o.push('}')
    }
}
impl<A: Canon, B: Canon> Canon for (A, B) {
    fn canon(&self, o: &mut String) { o.push('('); self.0.canon(o); o.push(','); self.1.canon(o); o.push(')') }
}
impl<A: Canon, B: Canon, C: Canon> Canon for (A, B, C) {
    fn canon(&self, o: &mut String) {
        o.push('('); self.0.canon(o); o.push(','); self.1.canon(o); o.push(','); self.2.canon(o); o.push(')')
    }
}
''']
for name, text in items.items():
    if ' type ' in ' ' + text.split('=')[0]:
        continue
    body = ' o.push(\',\');'.join(f' self.{n}.canon(o);' for n, _, _ in fields(text))
    canon.append(f"impl Canon for {name} {{ fn canon(&self, o: &mut String) {{ o.push('<');{body} o.push('>') }} }}")

main = r'''
type Declarations = ''' + DECLARATIONS + r''';

fn run<T: serde::de::DeserializeOwned + Canon>(bytes: &[u8]) -> String {
    match serde_json::from_slice::<T>(bytes) {
        Ok(v) => { let mut o = String::from("OK "); v.canon(&mut o); o }
        Err(e) => format!("ERR {}", e.to_string().bytes().map(|b| format!("{b:02x}")).collect::<String>()),
    }
}

fn write<T: serde::de::DeserializeOwned + Serialize>(bytes: &[u8]) -> String {
    let hex = |b: Vec<u8>| b.iter().map(|b| format!("{b:02x}")).collect::<String>();
    match serde_json::from_slice::<T>(bytes) {
        Ok(v) => format!("OK {} {}", hex(serde_json::to_vec(&v).unwrap()), hex(serde_json::to_vec(&serde_json::to_value(&v).unwrap()).unwrap())),
        Err(_) => "ERR".to_owned(),
    }
}

fn main() {
    use std::io::{BufRead, Write};
    let writing = std::env::args().nth(1).as_deref() == Some("write");
    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::new(stdout.lock());
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let (kind, hex) = line.split_once(' ').unwrap_or((&line, ""));
        let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect();
        let answer = match (kind, writing) {
''' + ''.join(f'            ("{n}", false) => run::<{n}>(&bytes),\n            ("{n}", true) => write::<{n}>(&bytes),\n' for n in roots) + r'''            _ => panic!("unknown type {kind}"),
        };
        writeln!(out, "{answer}").unwrap();
    }
}
'''
package = work / 'json_ref'
(package / 'src').mkdir(parents=True, exist_ok=True)
header = '#![allow(dead_code)]\nuse serde::{Deserialize, Serialize};\nuse std::collections::BTreeMap;\n\n'
rust = header + '\n\n'.join(strip_paths(t) for t in items.values()) + '\n' + '\n'.join(canon) + main
(package / 'src/main.rs').write_text(rust)
lock = (tree / 'Cargo.lock').read_text()
version = lambda crate: re.search(rf'name = "{crate}"\nversion = "([^"]+)"', lock).group(1)
(package / 'Cargo.toml').write_text(f'''[package]
name = "json_ref"
version = "0.0.0"
edition = "2021"
publish = false

[dependencies]
serde = {{ version = "={version('serde')}", features = ["derive"] }}
serde_json = "={version('serde_json')}"

[workspace]
''')
# The tree's lockfile pins every transitive crate (zmij, itoa, memchr);
# cargo drops the entries this package does not use.
(package / 'Cargo.lock').write_text(lock)
subprocess.run(['cargo', 'build', '--offline', '--release', '--quiet'], cwd=package, check=True)
target = Path(os.environ.get('CARGO_TARGET_DIR', package / 'target'))
locked = (package / 'Cargo.lock').read_text()
for crate in ('serde', 'serde_json', 'zmij', 'itoa', 'memchr'):
    assert version(crate) == re.search(rf'name = "{crate}"\nversion = "([^"]+)"', locked).group(1), crate
written = [w | skips.get(i, 0) for i, w in enumerate(schema)]
(work / 'write-schemas.json').write_text(json.dumps(dict(schema=[str(w) for w in written], names=names.hex(), roots=roots)))
(work / 'schemas.json').write_text(json.dumps(dict(schema=[str(w) for w in schema], names=names.hex(), roots=roots,
                                                    versions={c: version(c) for c in ('serde', 'serde_json', 'zmij')})))
print(target / 'release/json_ref')
