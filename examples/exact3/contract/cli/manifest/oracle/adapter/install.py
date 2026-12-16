"""Install bindings only in an isolated Cargo workspace."""
from pathlib import Path
import os, re, shutil

base=Path(__file__).parent
src=Path('contract/cli/src')
assert (Path('.mf-copy')).exists()
shutil.copyfile(base/'bridge.rs',src/'manifest/bridge.rs')
with (src/'manifest.rs').open('a') as f:
    f.write('\n#[allow(dead_code,unused_imports)]\npub(crate) mod bridge;\n')

with (src/'strings.rs').open('a') as f:
    f.write('\n'+(base/'tables.rs').read_text())

def replace(path,name,body):
    file=src/(path+'.rs')
    text=file.read_text()
    m=re.search(r'(?m)^([ \t]*)(?:pub(?:\((?:crate|super)\))? )?fn '+name+r'\([^{}]*?\{',text)
    assert m, name
    # Match the end of this item at the declaration's indentation.
    stop=text.index('\n'+m[1]+'}',m.end())
    file.write_text(text[:m.end()]+'\n'+m[1]+'    '+body+text[stop:])

libs=['entries','grant_text','publication','expression','headers','directory','codec']
for lib in libs:
    assert (Path(os.environ['MF_WORK'])/('lib'+lib+'.a')).is_file()
import subprocess
work=Path(os.environ['MF_WORK'])
(work/'binding.rs').write_text('''pub mod bindings {include!("abi/entries.rs");}
pub mod grant {include!("abi/grant_text.rs");}
'''+''.join(f'pub mod {lib} {{include!("abi/{lib}.rs");}}\n' for lib in libs[2:]))
subprocess.run(['rustc','--crate-name','manifest_k','--edition=2024','--crate-type=rlib',
                'binding.rs','-O','-Lnative=.',*['-lstatic='+lib for lib in libs]],cwd=work,check=True)

from methods import methods
methods(replace)

with (src/'manifest/schema.rs').open('a') as f:
    f.write('\n'+(base/'pattern.rs').read_text())
