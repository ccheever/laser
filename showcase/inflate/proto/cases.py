"""Synthetic bitstreams: directed strictness boundaries and overlap families."""
from block_oracle import ORDER, LB, LE, DB, DE

class Writer:
    def __init__(self):
        self.bits = []
    def put(self,x,n):
        self.bits.extend((x >> i)&1 for i in range(n))
    def align(self,padding=0):
        while len(self.bits)%8:
            self.put(padding,1)
    def bytes(self):
        return bytes(sum(self.bits[j+i]<<i for i in range(min(8,len(self.bits)-j)))
                     for j in range(0,len(self.bits),8))
    def flush(self,padding=0):
        self.put(0,3); self.align(padding); self.put(0,16); self.put(65535,16)

def codes(lengths):
    counts = [lengths.count(i) for i in range(16)]; counts[0] = 0
    code,nxt,result = 0,[0]*16,{}
    for n in range(1,16):
        code = (code+counts[n-1])*2; nxt[n] = code
    for sym,n in enumerate(lengths):
        if n:
            result[sym] = (nxt[n],n); nxt[n] += 1
    return result

def emit(w,table,sym):
    x,n = table[sym]
    for i in range(n-1,-1,-1):
        w.put((x>>i)&1,1)

FL = codes([8]*144+[9]*112+[7]*24+[8]*8)
FD = codes([5]*32)

def fixed(tokens,final=0,flush=True):
    w = Writer(); w.put(final,1); w.put(1,2)
    for t in tokens:
        if isinstance(t,int):
            emit(w,FL,t)
        else:
            length,dist = t
            code = next(i for i in range(29) if LB[i] <= length <= LB[i]+(1<<LE[i])-1)
            emit(w,FL,257+code); w.put(length-LB[code],LE[code])
            code = next(i for i in range(30) if DB[i] <= dist <= DB[i]+(1<<DE[i])-1)
            emit(w,FD,code); w.put(dist-DB[code],DE[code])
    emit(w,FL,256)
    if flush:
        w.flush()
    return b'\x78\x9c'+w.bytes()

def dynamic(lit,dist,pre=None,tokens=None,raw_lengths=None,nl=None):
    w = Writer(); w.put(4,3)
    nl = len(lit) if nl is None else nl
    w.put(nl-257,5); w.put(len(dist)-1,5)
    if pre is None:
        pre = [4]*13+[5]*6  # 13/16 + 6/32 == 1
    nc = max(4,max(i+1 for i,x in enumerate(ORDER) if pre[x]))
    w.put(nc-4,4)
    for i in range(nc):
        w.put(pre[ORDER[i]],3)
    pc = codes(pre)
    if raw_lengths is None:
        raw_lengths = lit+dist
    for item in raw_lengths:
        if isinstance(item,tuple):
            sym,x = item; emit(w,pc,sym)
            w.put(x,{16:2,17:3,18:7}[sym])
        else:
            emit(w,pc,item)
    if tokens:
        lc,dc = codes(lit),codes(dist)
        for kind,sym,extra,n in tokens:
            if kind == 'raw':
                w.put(sym,n)
            else:
                emit(w,lc if kind == 'lit' else dc,sym); w.put(extra,n)
    w.flush()
    return b'\x78\x9c'+w.bytes()

def directed():
    valid = fixed([65,66,67,(258,3)])
    yield 'valid-fixed',valid,261
    yield 'final-block',fixed([65],final=1),1024
    yield 'missing-sync-flush',fixed([65],flush=False),1024
    yield 'distance-beyond-history',fixed([(3,1)]),1024
    yield 'length-284-extra31',fixed([65,(258,1)]),259
    yield 'output-cap',valid,260
    yield 'trailing-byte',valid+b'\x00',1024
    yield 'header-CM',b'\x79\x18'+valid[2:],1024
    yield 'header-CINFO',b'\x88\x1c'+valid[2:],1024
    yield 'header-FCHECK',b'\x78\x9d'+valid[2:],1024
    yield 'header-FDICT',b'\x78\x20\0\0\0\0'+valid[2:],1024
    yield 'repeated-header',b'\x78\x9c'+valid,1024
    yield 'reserved-block',b'\x78\x9c\x06\0\0\xff\xff',1024
    yield 'stored-mismatch',b'\x78\x9c\0\0\0\0\0',1024
    yield 'nonzero-stored-padding',b'\x78\x9c\xf8\0\0\xff\xff',0
    for reserved in [286,287]:
        yield 'reserved-length',fixed([reserved]),1024
    for reserved in [30,31]:
        w = Writer(); w.put(2,3); emit(w,FL,65); emit(w,FL,257); emit(w,FD,reserved); w.flush()
        yield 'reserved-distance',b'\x78\x9c'+w.bytes(),1024
    lit = [0]*257; lit[256] = 1
    yield 'empty-distance-unused',dynamic(lit,[0],tokens=[('lit',256,0,0)]),0
    for nd in [31,32]:
        yield 'reserved-distance-unused',dynamic(lit,[1,1]+[0]*(nd-2),tokens=[('lit',256,0,0)]),0
    yield 'one-symbol-invalid-slot',dynamic(lit,[0],tokens=[('raw',1,0,1)]),1024
    for alphabet in ['pre','literal','distance']:
        pre = [4]*13+[5]*6
        l,d = lit[:],[1,1]
        if alphabet == 'pre':
            pre = [1]*19
        elif alphabet == 'literal':
            l[0] = l[1] = 1
        else:
            d = [1,1,1]
        yield 'oversubscribed-'+alphabet,dynamic(l,d,pre=pre),1024
    for alphabet in ['pre','literal','distance']:
        pre = [4]*13+[5]*6
        l,d = lit[:],[1]
        if alphabet == 'pre':
            pre = [5]*19
        elif alphabet == 'literal':
            l[256] = 2
        else:
            d = [2]
        yield 'incomplete-'+alphabet,dynamic(l,d,pre=pre),1024
    no_eob = [0]*257; no_eob[65] = 1
    yield 'missing-EOB',dynamic(no_eob,[0]),1024
    yield 'repeat16-without-previous',dynamic(lit,[0],raw_lengths=[(16,0)]),1024
    yield 'repeat-overflow',dynamic(lit,[0],raw_lengths=[(18,127)]*2),1024
    yield 'invalid-HLIT',dynamic(lit,[0],nl=287),1024
    l = [0]*258; l[256] = l[257] = 1
    yield 'empty-distance-used',dynamic(l,[0],tokens=[('lit',257,0,0)]),1024
    # Complete minimal trees, repeat crossing the literal/distance boundary.
    l = [0]*258; l[65] = 1; l[256] = l[257] = 2
    d = [2,2,2,2]
    raw = l[:257]+[(16,2)]  # five copies: final literal then four distances
    yield 'repeat-crosses-boundary',dynamic(l,d,raw_lengths=raw,tokens=[('lit',256,0,0)]),0
    yield 'multiple-flushes',b'\x78\x9c'+b'\0\0\0\xff\xff'*2,0
    yield 'missing-final-flush-after-flush',b'\x78\x9c\0\0\0\xff\xff'+fixed([65],flush=False)[2:],1024
    # CMF CINFO=0 advertises 256 bytes; the match is otherwise available.
    yield 'advertised-window',b'\x08\x99'+fixed([65]*257+[(3,257)])[2:],1024
    for dist in range(1,65):
        for length in [3,7,8,9,15,16,17,31,32,33,257,258]:
            tokens = [65+i%23 for i in range(dist)]+[(length,dist)]
            packet = fixed(tokens)
            yield 'overlap',packet,dist+length
            yield 'overlap-slack',packet,dist+length+512
            yield 'overlap-cap',packet,dist+length-1
