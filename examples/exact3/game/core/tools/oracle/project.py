"""Private names for the Data view and shortest decimal helpers in Core's flat join."""
from pathlib import Path
import re
import sys
home=Path(__file__).resolve().parents[1]
base=home/'vendor/base'
data=home/'vendor/game/data'
s=(base/'fields.lsrk').read_text()+'\n'+(base/'number.lsrk').read_text()
s+='\n'+(data/'view.lsrk').read_text()
parts=re.split(r'(?m)(?=^(?:pub )?(?:fn|record) \w+)',s)
decl={}
for bit in parts[1:]:
    name=re.match(r'(?:pub )?(?:fn|record) (\w+)',bit)[1]
    decl[name]=bit.split('@export_abi')[0].split('from "')[0].strip()
names={'gd_view','gd_path_names'}
while True:
    reach=names|{w for n in names for w in re.findall(r'\b\w+\b',decl[n]) if w in decl}
    if names==reach: break
    names=reach
rename={n:('GcToolsWidth' if n=='base_Width' else 'gc_tools_'+n) for n in names}
rename.update(gd_number='gc_tools_decimal',GD_ESCAPE='GC_TOOLS_ESCAPE')
src=(data/'escape.lsrk').read_text()+'\n'+'\n\n'.join(v for n,v in decl.items() if n in names)+'\n'
src=re.sub(r'\b\w+\b',lambda m:rename.get(m[0],m[0]),src)
src='// Private projection of Game Data and base. See oracle/project.py.\n'+src.replace('pub fn ','fn ').replace('pub record ','record ')
src=src.replace('diff: bool) -> u32:\n\tfacets','diff: bool, root: u32) -> u32:\n\tfacets').replace('var p: u32=0\n\tvar depth:', 'var p: u32=root\n\tvar depth:')
if '--write' in sys.argv: (home/'view.lsrk').write_text(src)
else: assert (home/'view.lsrk').read_text()==src
