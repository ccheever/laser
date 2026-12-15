import sys,struct
from collections import defaultdict
groups=defaultdict(list)
for row in open(sys.argv[1]):
    op,*args=row.split()
    groups[op].append(struct.pack('<'+'I'*len(args),*map(int,args)))
for op,rows in groups.items():
    chunk={"around":10,"rig":2}.get(op,64)
    for i in range(0,len(rows),chunk):
        data=''.join('\\x%02x'%x for x in b''.join(rows[i:i+chunk]))
        print(f'pub fn test_gc_views_{op}_{i}() -> bool:')
        print(f'\treturn gc_views_replay_{op}(b"{data}")')
