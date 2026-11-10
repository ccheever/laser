"""Independent slow bit-at-a-time gateway specification for differential tests.

No lookup tables, reservoir, or candidate code. Strict RFC-shaped tree validation
and increasing-byte matches. Deliberately kept separate from stock zlib adapters.
"""
class Refusal(Exception):
    pass

class Bits:
    def __init__(self, data):
        self.data, self.pos = data, 0
    def read(self, n):
        if self.pos+n > len(self.data)*8:
            raise Refusal('truncation')
        x = 0
        for i in range(n):
            x |= ((self.data[self.pos//8] >> (self.pos%8)) & 1) << i
            self.pos += 1
        return x
    def align(self):
        self.pos = (self.pos+7)//8*8

class Tree:
    def __init__(self, lengths, kind):
        self.map = {}
        count = [lengths.count(i) for i in range(16)]
        maximum = max(lengths)
        if maximum == 0:
            if kind != 'distance':
                raise Refusal('empty tree')
            return
        left = 1
        for n in range(1,16):
            left = left*2-count[n]
            if left < 0:
                raise Refusal('oversubscribed')
        if left and (kind == 'precode' or maximum != 1):
            raise Refusal('incomplete')
        count[0] = 0
        code, next_code = 0, [0]*16
        for n in range(1,16):
            code = (code+count[n-1])*2
            next_code[n] = code
        for sym,n in enumerate(lengths):
            if n:
                self.map[n,next_code[n]] = sym
                next_code[n] += 1
    def decode(self,b):
        code = 0
        for n in range(1,16):
            code = code*2+b.read(1)
            if (n,code) in self.map:
                return self.map[n,code]
        raise Refusal('invalid slot')

LB = [3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258]
LE = [0]*8+[1]*4+[2]*4+[3]*4+[4]*4+[5]*4+[0]
DB = [1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577]
DE = [0]*4+[i for i in range(1,14) for _ in range(2)]
FIXED_L = Tree([8]*144+[9]*112+[7]*24+[8]*8,'literal')
FIXED_D = Tree([5]*32,'distance')
ORDER = [16,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15]

def decode(data,cap,history=b'',window=32768,header_seen=False):
    if len(data) > 16777216 or cap > 16777216:
        raise Refusal('limit')
    b = Bits(data)
    if not header_seen:
        cmf,flg = b.read(8),b.read(8)
        if cmf&15 != 8 or cmf>>4 > 7 or flg&32 or (cmf*256+flg)%31:
            raise Refusal('header')
        window = 1 << ((cmf>>4)+8)
    out,ended = bytearray(),False
    while True:
        if b.read(1):
            raise Refusal('final')
        kind = b.read(2)
        if kind == 3:
            raise Refusal('block type')
        if kind == 0:
            b.align()
            length,inverse = b.read(16),b.read(16)
            if length^inverse != 65535:
                raise Refusal('stored length')
            if length > cap-len(out):
                raise Refusal('cap')
            out.extend(b.read(8) for _ in range(length))
            ended = length == 0
        else:
            lt,dt = FIXED_L,FIXED_D
            if kind == 2:
                nl,nd,nc = b.read(5)+257,b.read(5)+1,b.read(4)+4
                if nl > 286:
                    raise Refusal('HLIT')
                pre = [0]*19
                for i in range(nc):
                    pre[ORDER[i]] = b.read(3)
                pt = Tree(pre,'precode')
                lens = []
                while len(lens) < nl+nd:
                    sym = pt.decode(b)
                    if sym < 16:
                        lens.append(sym)
                    else:
                        if sym == 16:
                            if not lens:
                                raise Refusal('repeat previous')
                            value,count = lens[-1],b.read(2)+3
                        elif sym == 17:
                            value,count = 0,b.read(3)+3
                        else:
                            value,count = 0,b.read(7)+11
                        if count > nl+nd-len(lens):
                            raise Refusal('repeat overflow')
                        lens.extend([value]*count)
                if not lens[256]:
                    raise Refusal('missing EOB')
                lt,dt = Tree(lens[:nl],'literal'),Tree(lens[nl:],'distance')
            while True:
                sym = lt.decode(b)
                if sym < 256:
                    if len(out) == cap:
                        raise Refusal('cap')
                    out.append(sym)
                elif sym == 256:
                    break
                else:
                    if sym > 285:
                        raise Refusal('reserved length')
                    length = LB[sym-257]+b.read(LE[sym-257])
                    sym = dt.decode(b)
                    if sym > 29:
                        raise Refusal('reserved distance')
                    dist = DB[sym]+b.read(DE[sym])
                    if dist > window or dist > len(history)+len(out):
                        raise Refusal('distance')
                    if length > cap-len(out):
                        raise Refusal('cap')
                    for _ in range(length):
                        index = len(out)-dist
                        out.append(out[index] if index >= 0 else history[index])
            ended = False
        if b.pos == len(data)*8:
            if not ended:
                raise Refusal('missing sync flush')
            return bytes(out),(history+out)[-window:],window
