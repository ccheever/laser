"""Build the experimental adapter only in a private copy of the pinned workspace."""
from pathlib import Path
import shutil,os

root=Path(os.environ['LANE_ROOT'])
dst=root/'scratch/integrated'
if not dst.exists(): shutil.copytree(root/'rust',dst,symlinks=True)
here=dst/'js/value/src'
def replace(name,fn,body):
    p=here/(name+'.rs')
    s=p.read_text()
    i=s.index('{',s.index('pub fn '+fn+'('))
    j=s.index('\n}',i)
    p.write_text(s[:i+1]+'\n'+body+s[j:])
shutil.copy(root/'scratch/value.rs',here/'k.rs')
(here/'lib.rs').write_text((root/'rust/js/value/src/lib.rs').read_text()+'\n#[allow(unused)] mod k;\n')
replace('declared','array_index','''    let x = crate::k::jv_array_index(token.as_bytes()).expect("K index");
    x.ok.then_some(x.value as usize)''')
