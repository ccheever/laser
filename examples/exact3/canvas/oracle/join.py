import sys, re
from pathlib import Path
crate=sys.argv[1]
src,work=map(Path,sys.argv[2:4])
library=len(sys.argv)>4
files=sorted((src/'vendor/libm').glob('*.lsrk'))+sorted((src/'vendor/base').glob('*.lsrk'))+sorted((src/'vendor/color/num').glob('*.lsrk'))+sorted((src/'vendor/color').glob('*.lsrk'))+sorted((src/'vendor/svg').glob('*.lsrk'))+sorted(src.glob('*.lsrk'))
if not library: files+=sorted(p for p in (src/'shared').glob('*.lsrk') if not p.name.endswith('_tests.lsrk'))+[src/'oracle/base.lsrk']+[src/'oracle/replay.lsrk']
with (work/(crate+'.lsrk')).open('w') as k:
 names = {}
 for f in files:
  source = re.sub(r'^from "fields[.]lsrk" import .*$', "", f.read_text(), flags=re.M)
  for name in re.findall(r'^(?:pub )?(?:fn|const|record) (\w+)', source, re.M):
   if name in names: raise ValueError(f"Duplicate {name} in {f} and {names[name]}")
   names[name] = f
  print(source,file=k)
 if library: sys.exit(0)
 lines=(work/'vectors.tsv').read_text().splitlines()
 for i,line in enumerate(lines):
  if i%12==0:
   print(f'\n@export_abi\nfn test_{crate}_vectors_{i}() -> bool:\n\tfacets no_gc, fuel',file=k)
  kind,data,want=line.split('\t')
  print(f'\tif not {crate}_replay_{kind}(s: {data},want: {want}): return false',file=k)
  if i%12==11 or i==len(lines)-1:print('\treturn true',file=k)
print(len(lines),'Rust vectors')
