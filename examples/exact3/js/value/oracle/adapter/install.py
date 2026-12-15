"""Build the experimental adapter only in a private copy of the pinned workspace."""
from pathlib import Path
import shutil, os

root = Path(os.environ['RUST_TREE'])
out = Path(os.environ['JV_OUT'])
dst = out/'integrated'
def ignore(directory, names):
    skipped = set(shutil.ignore_patterns('.git', 'target')(directory, names))
    outputs = {out.resolve(), out.parent.resolve(), Path(os.environ['LASER_CACHE_DIR']).resolve()}
    for n in names:
        if (Path(directory)/n).resolve() in outputs:
            skipped.add(n)
    return skipped

# Refresh the private workspace even when Cargo caches survive a pin change.
# Never follow a previous adapter's links into the source tree.
stamp = out/'installed-by-js-value'
if dst.exists():
    if dst.is_symlink() or not stamp.is_file():
        raise RuntimeError('use a fresh CARGO_TARGET_DIR for the adapter workspace')
    shutil.rmtree(dst)
stamp.touch()
shutil.copytree(root, dst, symlinks=True, ignore=ignore)
src = root/'js/value/src'
here = dst/'js/value/src'
shutil.copy(out/'adapter-build/value.rs', here/'k.rs')
shutil.copy('oracle/plan.rs', here/'table.rs')
(here/'lib.rs').write_text((src/'lib.rs').read_text()+'\n#[allow(unused)] mod k;\nmod table;\n')
tests = (src/'declared.rs').read_text()
(here/'declared.rs').write_text(Path('oracle/adapter/declared.rs').read_text() +
                                '\n' + tests[tests.index('#[cfg(test)]'):])
shutil.copy('oracle/adapter/bridge.rs', here/'bridge.rs')
with (here/'lib.rs').open('a') as lib:
    lib.write('mod bridge;\n')
decode = (src/'decode.rs').read_text()
(here/'decode.rs').write_text(Path('oracle/adapter/decode.rs').read_text() +
                              '\n' + decode[decode.index('#[cfg(test)]\nmod tests'):])
# Preserve the pinned Rust constants, enums, SlabColumn and RowMeta verbatim.
slab = (src/'slab.rs').read_text()
items = slab[slab.index('pub const SLAB_MAGIC'):slab.index('impl ColumnKind')]
for name in ('SlabColumn', 'RowMeta'):
    start = slab.index('pub struct ' + name + ' {')
    items += slab[slab.rindex('#[derive', 0, start):slab.index('\n}', start)+2] + '\n'
(here/'slab.rs').write_text(items + Path('oracle/adapter/slab.rs').read_text())
shutil.copy('oracle/adapter/transfer.rs', here/'transfer.rs')
with (here/'lib.rs').open('a') as lib:
    lib.write('mod transfer;\n')

def replace(s, fn, expr, indent=''):
    i = s.index('{', s.index('pub fn ' + fn + '('))
    j = s.index('\n' + indent + '}', i)
    return s[:i+1] + '\n    ' + indent + expr + s[j:]

lib = (here/'lib.rs').read_text()
lib = replace(lib, 'from_json', 'transfer::native(j, shape, false)')
lib = replace(lib, 'project_json', 'transfer::native(j, shape, true)')
lib = (lib[:lib.index('impl PartialEq for RecordFields')] +
       lib[lib.index('impl Deref'):lib.index('impl PartialEq for Shape')] +
       Path('oracle/adapter/shapes.rs').read_text() +
       lib[lib.index('impl Shape {'):lib.index('pub(crate) fn from_lean')] +
       lib[lib.index('#[allow(unused)] mod k;'):])
lib = lib.replace('Plan, TypeKind,', 'Plan,').replace('use std::rc::Rc;', '').replace(
    'use std::collections::{HashMap, HashSet};','')
(here/'lib.rs').write_text(lib)
json = (src/'json.rs').read_text()
json = replace(json, 'reply', 'crate::transfer::tree(bytes, Some(shape))')
json = replace(json, 'encode', 'crate::transfer::encode(v, shape)')
json = replace(json, 'decode', 'crate::transfer::decode(j, shape)')
# Keep public representations, constructor conversions and formatting glue.
def section(a,b):
    return json[json.index(a):json.index(b)]
items = json[:json.index('impl Object {')].replace('use exact_num::Piece;', '')
items = items.replace('Clone, PartialEq, Default)]\npub enum Json','Default)]\npub enum Json')
items = items.replace('Copy, PartialEq)]','Copy)]')
items = items.replace('Clone, PartialEq, Default)]\npub struct Object','Default)]\npub struct Object')
(here/'json.rs').write_text(items + Path('oracle/adapter/json.rs').read_text()
    + section('impl FromIterator','impl Json {')
    + section('impl fmt::Display','impl Index<usize>')
    + section('impl PartialEq<bool>', 'impl PartialEq<str>')
    + section('impl From<bool>', 'impl From<i64>')
    + section('impl From<f64>', 'impl From<Json>')
    + json[json.rindex('#[cfg(test)]'):])
parse = (src/'parse.rs').read_text()
parse = replace(parse, 'parse', 'crate::transfer::tree(bytes, None).map(|r|r.fields)')
codes = parse.split('enum Code {', 1)[1].split('}', 1)[0]
arms = ''.join(f'{i} => Code::{name.strip()},\n' for i, name in
               enumerate(codes.strip().rstrip(',').split(','), 1))
parse = (parse[:parse.index('impl Code')].replace('{Json, Number, Object}','Json')
    + """impl fmt::Display for Error {
    fn fmt(&self, f:&mut fmt::Formatter<'_>)->fmt::Result {
        let msg = crate::bridge::call(|dst|crate::k::jv_display(self.code as u32+1,
            self.line as u64,self.column as u64,dst).unwrap()).unwrap();
        f.write_str(std::str::from_utf8(&msg).unwrap())
    }
}
""" + parse[parse.index('impl std::error'):parse.index('/// What a caller')])
(here/'parse.rs').write_text(parse + '''
pub(crate) fn received(tag:u8,line:usize,column:usize) -> Error {
    let code = match tag {
''' + arms + '''
        _ => unreachable!()
    };
    Error { code, line, column }
}
''')
