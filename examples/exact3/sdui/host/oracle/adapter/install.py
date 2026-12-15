"""Replace selected bodies only in the scratch workspace. Never edit test sources."""
import os, re, shutil
from pathlib import Path
work=Path(os.environ['TMPDIR'])
ref=work/'reference'
host=ref/'sdui/host'
src=host/'src'
original=Path(os.environ['RUST_TREE'])/'sdui/host'
adapter=Path(__file__).parent
shutil.copytree(original/'src',src,dirs_exist_ok=True)
for test in (original/'tests').glob('*.rs'):
    assert test.read_bytes()==(host/'tests'/test.name).read_bytes()
(host/'build.rs').write_text('''
fn main(){
    println!("cargo:rustc-link-search=native={}/abi",std::env::var("TMPDIR").unwrap());
    println!("cargo:rustc-link-lib=static=host");
}
''')
shutil.copyfile(work/'abi/host.rs',src/'k.rs')
with open(src/'lib.rs','a') as f:
    f.write('\nmod k;\n')
def replace(file,name,body):
    path=src/(file+'.rs')
    text=path.read_text()
    match=re.search(r'(?m)^(?P<indent> *)(?:pub(?:\(crate\))? )?fn '+name+r'\b[^\{]+\{',text)
    assert match,name
    stop=text.index('\n'+match['indent']+'}',match.end())
    path.write_text(text[:match.end()]+'\n'+body+'\n'+text[stop:])
replace('scene_project','role_for_kind','Some(crate::k::sh_role(kind as u32).unwrap())')
shutil.copyfile(adapter/'bridge.rs',src/'bridge.rs')
with open(src/'lib.rs','a') as f:
    f.write('mod bridge;\n')
leaf=(original/'src/leaf_scene.rs').read_text()
leaf=leaf[leaf.index('pub const SDV1_MAGIC'):leaf.index('pub fn encode_sdv1')]
leaf=leaf[:leaf.rindex('}')+1]
(src/'leaf_scene.rs').write_text(leaf+'\n'+(adapter/'leaf.rs').read_text())
