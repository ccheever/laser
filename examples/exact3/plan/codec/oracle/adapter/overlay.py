"""Install the K image ABI only in an isolated copy of the Rust workspace."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parents[2]/'semantics/oracle/adapter'))
from project import projection
from carriers import decode
sys.path.insert(0,str(here.parent))
from names import write
work=Path.cwd()
rust=Path(os.environ['RUST_TREE'])
tree=work/'overlay'
shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
tables=json.loads((rust/'plan/tables/format.json').read_text())['tables']
names=[t['name'] for t in tables]
project=projection(tables,names).replace("r.path.0.to_le_bytes()", "r.path.raw_for_icon().0.to_le_bytes()")
project+='\nfn row_counts(p:&Plan)->[u32;'+str(len(names))+']{[\n'
project+=''.join('    u32::try_from(p.'+name+'.len()).unwrap(),\n' for name in names)+']}\n'
project+='fn presence(p:&Plan)->Vec<u8>{ let mut v=vec!['
project+=''.join('p.'+key+'.is_some() as u8,' for key in ['router','locale','format','snapshot_refresh'])+'];\n'
for t in tables:
    opts=[f['name'] for f in t['fields'] if f['codec'].startswith('opt:')]
    if opts:
        project+='for r in p.'+t['name']+'.iter(){'
        project+=''.join('v.push(r.'+key+'.is_some() as u8);' for key in opts)+'}\n'
project+='v}\n'
plan=tree/'plan'
src=plan/'src'
(src/'projection.rs').write_text(project)
shutil.copyfile(here/'codec_k.rs',src/'codec_k.rs')
shutil.copyfile(here/'errors.rs',src/'errors.rs')
pool=src/'pool.rs'
assert not pool.is_symlink()
pool.write_text(pool.read_text()+(here/'decoded_pool.rs').read_text())
shutil.copyfile(rust/'plan/tables/format.json',work/'format.json')
write(work)
shutil.copyfile(work/'field_names.rs',src/'field_names.rs')
lib=src/'lib.rs'
assert not lib.is_symlink() and (src/'lib.rs').read_text().count('mod components;')==1
# Append the private module after the source to preserve rustdoc test locations.
lib.write_text(lib.read_text()+'\nmod codec_k;\n')
path=plan/'build/codec.rs'
assert not path.is_symlink()
path.write_text((here/'catalog.rs').read_text()+'\n'+'''pub(super) fn write_encode_and_structure(w: &mut String, _: &Schema) {
    w.push_str(include_str!("methods.rs"));
}

pub(super) fn write_decode_and_validate(w: &mut String, _: &Schema) {
    w.push_str(include_str!("decode.rs"));
}
''')
(plan/'build/decode.rs').write_text(decode(tables))
shutil.copyfile(here/'methods.rs',plan/'build/methods.rs')
for suite in ['plan/tests','contract/lower/tests']:
    for path in (rust/suite).rglob('*'):
        if path.is_file():
            assert path.read_bytes()==(tree/path.relative_to(rust)).read_bytes()
subprocess.run([os.environ['PLAN_RUSTC'],'--crate-type=rlib','--crate-name=plan_codec_k',
                '--edition=2021','-O','imageabi/image.rs','-Lnative=.','-lstatic=image',
                '-o','libplan_codec_k.rlib'],check=True)
