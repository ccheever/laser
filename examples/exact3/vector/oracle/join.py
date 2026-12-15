import sys
from pathlib import Path
crate=sys.argv[1]
src,work=map(Path,sys.argv[2:])
files=sorted((src/'vendor/base').glob('*.lsrk'))+sorted(src.glob('*.lsrk'))+[src/'oracle/boundaries.lsrk',src/'oracle/replay.lsrk']
with (work/(crate+'.lsrk')).open('w') as k:
 for f in files:
  print(f.read_text(),file=k)
 lines=(work/'vectors.tsv').read_text().splitlines()
 for i,line in enumerate(lines):
  if i%12==0:
   print(f'\n@export_abi\nfn test_{crate}_vectors_{i}() -> bool:\n\tfacets no_gc, fuel',file=k)
  kind,data,want=line.split('\t')
  print(f'\tif not {crate}_replay_{kind}(s: {data},want: {want}): return false',file=k)
  if i%12==11 or i==len(lines)-1:print('\treturn true',file=k)
print(len(lines),'Rust vectors')
