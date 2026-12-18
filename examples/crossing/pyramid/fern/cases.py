from random import Random
rng=Random(16673)
def calc(vals):
    return sum(((sum(x>>(8*i)&255 for x in vals)+2)>>2)<<(8*i) for i in range(4))
def emit(words):
    return '['+','.join(map(str,words))+']'
for n in [*range(17),23,24,25,31,32,33,120,160,320,960,1024]:
    for pick in [lambda: rng.getrandbits(32), lambda: 0xffffffff, lambda: rng.getrandbits(32)&0x03030303]:
        a,b,d=([pick() for _ in range(k)] for k in [2*n,2*n,n])
        output=[calc(a[i:i+2]+b[i:i+2]) for i in range(0,n*2,2)]
        print(emit(a),emit(b),emit(d),'=> 1',emit(output))
