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
work=Path.cwd()
rust=Path(os.environ['RUST_TREE'])
tree=work/'overlay'
shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
tables=json.loads((rust/'plan/tables/format.json').read_text())['tables']
names=[t['name'] for t in tables]
project=projection(tables,names).replace("r.path.0.to_le_bytes()", "r.path.raw_for_icon().0.to_le_bytes()")
project+='\nfn row_counts(p:&Plan)->[u32;'+str(len(names))+']{[\n'
project+=''.join('    u32::try_from(p.'+name+'.len()).unwrap(),\n' for name in names)+']}\n'
plan=tree/'plan'
src=plan/'src'
(src/'projection.rs').write_text(project)
shutil.copyfile(here/'codec_k.rs',src/'codec_k.rs')
lib=src/'lib.rs'
assert not lib.is_symlink() and (src/'lib.rs').read_text().count('mod components;')==1
lib.write_text(lib.read_text().replace('mod components;','mod components;\nmod codec_k;'))
path=plan/'build/codec.rs'
assert not path.is_symlink()
text=path.read_text()
a=text.index('pub(super) fn write_encode_and_structure')
b=text.index('pub(super) fn write_decode_and_validate',a)
path.write_text(text[:a]+'''pub(super) fn write_encode_and_structure(w: &mut String, _: &Schema) {
    w.push_str(include_str!("methods.rs"));
}

'''+text[b:])
shutil.copyfile(here/'methods.rs',plan/'build/methods.rs')
for suite in ['plan/tests','contract/lower/tests']:
    for path in (rust/suite).rglob('*'):
        if path.is_file():
            assert path.read_bytes()==(tree/path.relative_to(rust)).read_bytes()
subprocess.run([os.environ['PLAN_RUSTC'],'--crate-type=rlib','--crate-name=plan_codec_k',
                '--edition=2021','-O','imageabi/image.rs','-Lnative=.','-lstatic=image',
                '-o','libplan_codec_k.rlib'],check=True)
