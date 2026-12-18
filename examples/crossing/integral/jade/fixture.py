import random
from pathlib import Path
r=random.Random(133)
def render(args): return ' '.join(str(a).replace(' ','') for a in args)
def row(data,prev):
    values=[]
    sums=[0]*4
    for x,p in enumerate(data):
        for c in range(4):
            sums[c]+=(p>>(8*c))&255
            values.append((sums[c]+prev[4*x+c])&0xffffffff)
    return values
def words(n): return [r.getrandbits(32) for _ in range(n)]
with Path('images').open('w') as out:
    for w,h in [(1,1),(1,9),(2,5),(3,3),(17,19),(32,4),(256,3),(1920,2)]:
        data=words(w*h)
        expected=[]
        prev=[0]*(4*w)
        for y in range(h):
            prev=row(data[y*w:(y+1)*w],prev)
            expected.extend(prev)
        print(render([w,h,data,words(4*w*h),'=>',1,expected]),file=out)
    print('0 0 [] [1] => 0 [1]',file=out)
    print('4294967295 4294967295 [] [] => 0 []',file=out)
with Path('cases').open('w') as out:
    for n in [*range(20),31,32,33,255,256,257,258,259,1024,1920,1921]:
        for fill in [None,4294967295]:
            src=[fill or r.getrandbits(32) for _ in range(n)]
            prev=[r.getrandbits(32) if i%3 else 4294967295 for i in range(4*n)]
            print(render([src,prev,[44]*(4*n),'=>',1,row(src,prev)]),file=out)
    print('[] [0] [2] => 0 [2]',file=out)
    print('[1] [1,2,3,4] [7] => 0 [7]',file=out)
