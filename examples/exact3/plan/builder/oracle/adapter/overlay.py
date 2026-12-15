"""Replace only the scratch builder, using generated signatures and K bindings."""
from pathlib import Path
import json
import os
import re
import shutil
import sys
import subprocess
from join import root,session
from methods import methods

here=Path(__file__).resolve().parent
codec=root/'codec/oracle/adapter'
sys.path.insert(0,str(codec))
sys.path.insert(0,str(root/'semantics/oracle/adapter'))
from project import projection
from carriers import decode,presence
from names import write

rust=Path(os.environ['RUST_TREE'])
work=Path.cwd()
original=(rust/'plan/src/builder.rs').read_text()
calls,entries,helpers=zip(*methods(original))
assert len(entries)==88
if sys.argv[1:]==['source']:
    (work/'construct.lsrk').write_text(session(''.join(entries),''.join(helpers)))
    sys.exit()

tree=work/'overlay'
shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
src=tree/'plan/src'
for name in ['builder.rs','lib.rs','pool.rs']: assert not (src/name).is_symlink()
shutil.copyfile(rust/'plan/tables/format.json',work/'format.json')
tables=json.loads((work/'format.json').read_text())['tables']
write(work)
shutil.copyfile(work/'field_names.rs',src/'field_names.rs')
pool=src/'pool.rs'
pool.write_text(pool.read_text()+(codec/'decoded_pool.rs').read_text())
lib=src/'lib.rs'
lib.write_text(lib.read_text()+'\n#[cfg(not(exact_core_no_std))]\nmod builder_carrier;\n')
carrier=projection(tables,[t['name'] for t in tables]).replace('r.path.0.to_le_bytes()','r.path.raw_for_icon().0.to_le_bytes()')
carrier+='\npub(super) '+presence(tables)
columns=(codec/'codec_k.rs').read_text()
carrier+='\npub(super) '+columns[columns.index('fn columns('):columns.index('pub(super) fn validate')]
(src/'builder_carrier.rs').write_text('use crate::{Plan, table_id};\n'+carrier+(codec/'errors.rs').read_text())
project=decode(tables)
project=project[project.index('    let label = |word|'):].rstrip()
assert project.endswith('}')
# Builder snapshots own every row. The codec's static loan constructor
# lives inside the generated module and is unavailable to the builder.
project,n=re.subn(r'if let Some\(source\)=lent \{\s*Rows::lent\(span\(source,w\[\d+\]\)\)\s*\} else \{','{',project[:-1])
assert n==2
face=original[original.index('/// One face'):original.index('/// A plan under construction.')]
scaffold=(here/'session.rs').read_text().replace('// FACE_DECLARATION',face)
scaffold=scaffold.replace('// PROJECT_CANDIDATE',project)
forwards=''.join('/// Call the corresponding K builder operation.\n'+method for method in calls)
scaffold=scaffold.replace('// FORWARDERS',forwards)
(src/'builder.rs').write_text(scaffold)
for suite in ['plan/tests','contract/lower/tests']:
    for path in (rust/suite).rglob('*'):
        if path.is_file(): assert path.read_bytes()==(tree/path.relative_to(rust)).read_bytes()
subprocess.run([os.environ['PLAN_RUSTC'],'--crate-type=rlib','--crate-name=plan_builder_k',
                '--edition=2021','-O','constructabi/construct.rs','-Lnative=.','-lstatic=construct',
                '-o','libplan_builder_k.rlib'],check=True)
