import sys,struct
from collections import defaultdict
groups=defaultdict(list)
for row in open(sys.argv[1]):
    op,*args=row.split()
    groups[op].append(struct.pack('<'+'I'*len(args),*map(int,args)))
    if op=="lens" and args[0] in ("2","3") and "--publication" in sys.argv:
        groups["publication"].append(groups[op][-1])
if "extent" in groups and ("--publication" in sys.argv or "--anchors" in sys.argv):
    groups["anchor_extent"]=groups["extent"]
if "audit" in groups and ("--publication" in sys.argv or "--effects" in sys.argv):
    groups["advice"]=groups["audit"]
if "audit" in groups:
    groups["findings"]=groups["audit"]
for op,rows in groups.items():
    chunk={"around":10,"rig":2,"batch":2,"rollback":1,"rewind":1,"boundary":1,"edited":1}.get(op,64)
    for i in range(0,len(rows),chunk):
        data=''.join('\\x%02x'%x for x in b''.join(rows[i:i+chunk]))
        print(f'pub fn test_gc_views_{op}_{i}() -> bool:')
        print(f'\treturn gc_views_replay_{op}(b"{data}")')
