"""Select a complete fixture replay for Wasm or a focused replay for kmutate."""
from pathlib import Path
import os,re,sys
work=Path(os.environ['FMT_WORK'])
group=Path(os.environ['FMT_GROUP'])
file=os.environ.get('FMT_FILE')
production=Path('.') if file else group
src=(work/'prefix.lsrk').read_text()+''.join((production/p).read_text() for p in (production/'sources.txt').read_text().split())
src+=(group/'../cursor/cst_build.lsrk').read_text()
src+=(group/'tests.lsrk').read_text()+(work/'vectors.lsrk').read_text()+(work/'documents.lsrk').read_text()+(work/'fixture.lsrk').read_text()
pieces=re.split(r'(?=^(?:pub )?(?:fn|record|sum|const) \w+)',src,flags=re.M)
decl={}
for part in pieces[1:]:
    key=re.match(r'(?:pub )?\w+ (\w+)',part)[1]
    assert key not in decl
    decl[key]=part.replace('@export_abi','')
names=[k for k in decl if k.startswith('test_cs_')]
if file:
    parts={
      'origin':['origin','invalid','capacity'],
      'tokens':['tokens','invalid','capacity','blocks','layout'],
      'blocks':['blocks','invalid','capacity'],
      'lines':['blocks','invalid','capacity','layout'],
      'equality':['float','layout'],
      'layout':['layout'],'headers':['layout'],'file':['layout'],'session':['modes']
    }[Path(file).stem]
    names=[k for k in names if any(k.startswith('test_cs_fmt_'+s) for s in parts)]
assert names
todo=names[:]
keep=set()
while todo:
    k=todo.pop()
    if k in keep:continue
    keep.add(k)
    todo.extend((set(re.findall(r'\b\w+\b',decl[k]))&decl.keys())-keep)
with open('suite.lsrk','w') as f:
    for k,body in decl.items():
        if k in keep:print(body,file=f)
    print('@export_abi\npub fn cs_fmt_suite(i: u32) -> bool:',file=f)
    for i,k in enumerate(names):print(f'  if i=={i}: return {k}()',file=f)
    print('  return false',file=f)
Path('suite.txt').write_text('\n'.join(names)+'\n')
