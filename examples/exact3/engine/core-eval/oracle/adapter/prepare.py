"""Build only a facade over the generated native ABI. Keep all tests at their pin."""
from pathlib import Path
import os, shutil
root=Path(os.environ['S'])/'adapter'
src=Path(os.environ['R'])/'src'
home=Path(__file__).parent
for pkg in ['eval','data','routes']:
    (root/pkg).mkdir(exist_ok=True,parents=True)
(root/'Cargo.toml').write_text('[workspace]\nmembers=["eval","data"]\nexclude=["routes"]\nresolver="2"\n')
manifest=Path('oracle/Cargo.toml').read_text().split('[[bin]]')[0]
manifest=manifest.replace('[package]', '[package]\nbuild="link.rs"').replace('ce-oracle','exact-core-eval').replace('0.1.0','0.1.1').replace('exact-core-eval={path="../../rust/engine/core-eval"}','exact-core-route={path="../routes"}')
(root/'eval/Cargo.toml').write_text(manifest.replace('../../rust','../../../rust')+'[lib]\npath="lib.rs"\n')
data=(src.parents[1]/'core-data/Cargo.toml').read_text()
data=data.replace('version.workspace = true','version="0.1.0"').replace('edition.workspace = true','edition="2021"').replace('license.workspace = true','').replace('"../../','"../../../rust/').replace('"../core"','"../../../rust/engine/core"').replace('"../core-eval"','"../eval"')
(root/'data/Cargo.toml').write_text(data+'\n[lib]\npath="../../../rust/engine/core-data/src/lib.rs"\n')
for filename in ['Cargo.lock','eval/build.rs']:
    path=home/Path(filename).name
    if path.exists(): shutil.copy(path,root/filename.replace('build.rs','link.rs'))
# Project private fields from the scope's actual Routes. Only the visibility
# of data in the isolated dependency changes. The reference retains its pin.
import re
route=src.parents[1]/'core-route'
toml=(route/'Cargo.toml').read_text().split('[dev-dependencies]')[0]
toml=toml.replace('version.workspace = true','version="0.1.1"').replace('edition.workspace = true','edition="2021"').replace('license.workspace = true','').replace('"../../','"../../../rust/')
(root/'routes/Cargo.toml').write_text(toml+'[lib]\npath="lib.rs"\n[lints.rust]\nunexpected_cfgs="allow"\n')
rs=(route/'src/lib.rs').read_text()
start=rs.index('struct StoredRedirect')
stop=rs.index('    rooted: bool,',start)+len('    rooted: bool,')
fields=re.sub(r'^    (\w+:)',r'    pub \1',rs[start:stop],flags=re.M)
(root/'routes/lib.rs').write_text(rs[:start]+fields.replace('struct Stored','pub struct Stored')+rs[stop:])
decl=(src/'lib.rs').read_text().replace("Opcode, Operand, Plan","Opcode, Plan").splitlines(True)
harvest=Path('oracle/harvest.rs').read_text()
with (root/'eval/lib.rs').open('w') as out:
    out.write('extern crate alloc;\n')
    copied=''.join(''.join(decl[a-1:z]) for a,z in [(33,33),(42,159),(340,446),(458,470)])
    # Audit round 3, R4: K prints Debug and compares PartialEq of the trap and site types (bridge.rs).
    for derive,kept,item in [('#[derive(Debug, Clone, Copy, PartialEq, Eq)]','#[derive(Clone, Copy, Eq)]','pub enum QuestionSite'),
                             ('#[derive(Debug, Clone, Copy, PartialEq, Eq)]','#[derive(Clone, Copy, Eq)]','pub enum ReadSite'),
                             ('#[derive(Debug, Clone, PartialEq)]','#[derive(Clone)]','pub enum Trap')]:
        assert copied.count(derive+'\n'+item)==1,item
        copied=copied.replace(derive+'\n'+item,kept+'\n'+item)
    out.write(copied)
    out.write(harvest[harvest.index('fn word'):harvest.index('fn vecrow')].replace('u32::try_from(n).expect("wire length")','narrow(n)'))
    out.write(harvest[harvest.index('fn enc('):harvest.index('mod strings_observer')])
    out.write(Path('oracle/route.rs').read_text().replace('seq(&[Value::list(rows), text(r.identity_queries()), n(0)])','scope_table(r, Value::list(rows), text(r.identity_queries()))'))
    out.write((home/'redirect.rs').read_text())
    out.write((home/'handles.rs').read_text())
    out.write((home/'bridge.rs').read_text())
    for mod in ['strings','lists','expressions']:
        out.write('pub mod '+mod+' {\n')
        out.write((home/(mod+'.rs')).read_text())
        original=(src/(mod+'.rs')).read_text()
        out.write(original[original.index('#[cfg(test)]'):])
        out.write('}\n')

# Handler addresses are ABI tokens. Build the two symbol tables from K.
import ast
wire=Path('wire.lsrk').read_text().splitlines()
with (root/'eval/lib.rs').open('a') as out:
    entries=[]
    for module,table in [('op','CE_HANDLERS'),('calls','CE_CALLS')]:
        names=ast.literal_eval(next(l for l in wire if l.startswith('const '+table+':')).split('=')[1]).decode().split('\0')
        out.write('pub mod '+module+' {use super::*;\n')
        if module=='calls':
            out.write('pub fn supports(id:exact_plan::Stdlib)->bool{k::ce_roster(id as u32).unwrap()!=BAD}\npub fn handler(id:exact_plan::Stdlib)->Option<Handler>{symbol(k::ce_handler(id as u32,true).unwrap())}\n')
        for index,name in enumerate(names):
            if not name: continue
            token=index if module=='op' else 33|(index<<8)
            if name not in names[:index]:
                out.write(f'#[inline(never)] pub fn {name}(f:&mut Frame<\'_>,s:&Step)->Result<(),Trap>{{(f.dispatch)(f.scope,{token},s)}}\n')
            entries.append(f'({token},{module}::{name})')
        out.write('}\n')
    entries.append('(62,projected)')
    out.write('static SYMBOLS:&[(u32,Handler)]=&['+','.join(entries)+'];\n')

# Type check every successful linked_body literal that the K replay
# compares byte for byte, including both op:: and calls:: handlers.
import struct
data=(root.parent/'ref/vectors/link.bin').read_bytes()
bodies=[]
while data:
    a,b,c,n=struct.unpack_from('<IIII',data,28)
    z=44+a+b+c+n
    if not data[20]:
        bodies.append(data[z-n:z].decode())
    data=data[z:]
with (root/'eval/lib.rs').open('a') as out:
    out.write('#[cfg(test)] mod linked_literals {use crate as exact_core_eval;\n')
    out.write('const _: &[&[crate::Step]]=&[\n'+',\n'.join(bodies)+'];}\n')
(root/'literal_count').write_text(str(len(bodies)))
# Cargo discovers every file in tests/, so start from an empty directory:
# a file left by an earlier run must not join the facade's suites.
shutil.rmtree(root/'eval/tests',ignore_errors=True)
(root/'eval/tests').mkdir()
shutil.copy(home/'abi.rs',root/'eval/tests/zz_abi.rs')

# Execute the same observed workload in a second process through the
# facade, including live lowering, linkage, call dispatch and callbacks.
ref = root.parent / 'ref'
for name in ['route','strings','lists','expressions','record','format_locales','untrusted']:
    text=(ref / (name+'.rs')).read_text()
    (root / 'eval' / (name+'.rs')).write_text(text.replace('../../rust/', '../../../rust/'))
(root/'eval/html.rs').write_text('pub use exact_core_eval::strings::escape_html;\n')
(root/'eval/observe.rs').write_text(harvest.replace('let n = a % b;', 'let n = ce::expressions::rem_f64(a,b);'))
with (root/'eval/Cargo.toml').open('a') as f:
    f.write('[[bin]]\nname="observe"\npath="observe.rs"\ntest=false\n')
