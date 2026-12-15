"""Build the experimental adapter only in a private copy of the pinned workspace."""
from pathlib import Path
import shutil, os

root = Path(os.environ['RUST_TREE'])
out = Path(os.environ['JV_OUT'])
dst = out/'integrated'
if not dst.exists():
    shutil.copytree(root, dst, symlinks=True, ignore=shutil.ignore_patterns('.git', 'target'))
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
begin = decode.index('{', decode.index('pub fn from_json_text('))
end = decode.index('\n}', begin)
(here/'decode.rs').write_text(decode[:begin+1] + '\n    crate::bridge::from_text(text, shape)' + decode[end:])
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
       '\nconst MAX_DEPTH: usize = 64;\n' +
       lib[lib.index('impl Shape {'):lib.index('pub(crate) fn from_lean')] +
       'pub(crate) use transfer::decode as from_lean;\n' +
       lib[lib.index('fn describe('):])
(here/'lib.rs').write_text(lib)
json = (src/'json.rs').read_text()
json = replace(json, 'reply', 'crate::transfer::tree(bytes, Some(shape))')
json = replace(json, 'encode', 'crate::transfer::encode(v, shape)')
json = replace(json, 'decode', 'crate::transfer::decode(j, shape)')
json = replace(json, 'write', 'crate::transfer::write(self, out)', '    ')
(here/'json.rs').write_text(json + '''
pub(crate) fn received(pairs:Vec<(String, Json)>) -> Json {
    Json::Object(Object(pairs))
}
''')
parse = (src/'parse.rs').read_text()
parse = replace(parse, 'parse', 'crate::transfer::tree(bytes, None).map(|r|r.fields)')
codes = parse.split('enum Code {', 1)[1].split('}', 1)[0]
arms = ''.join(f'{i} => Code::{name.strip()},\n' for i, name in
               enumerate(codes.strip().rstrip(',').split(','), 1))
(here/'parse.rs').write_text(parse + '''
pub(crate) fn received(tag:u8,line:usize,column:usize) -> Error {
    let code = match tag {
''' + arms + '''
        _ => unreachable!()
    };
    Error { code, line, column }
}
''')
