"""@ref LLP 0048.005#trial — rebuild routes.txt with LLVM MC and Python."""
import itertools
import re
import subprocess
import sys


def corpus():
    source=bytes((i*71+93)%256 for i in range(32))
    for width in [8,16]:
        for w,letter in [(1,'b'),(2,'h'),(4,'s'),(8,'d')]:
            n=width//w
            if n==1:
                continue
            t=f'{n}{letter}'
            lanes=[source[j+i*w:j+(i+1)*w] for j in (0,16) for i in range(n)]
            a=list(range(n))
            b=list(range(n,n*2))

            def route(op,ids,offset=None,unary=False):
                operands=', '.join(f'v{k}.{t}' for k in ([2,0] if unary else [2,0,1]))
                tail=f', #{offset}' if offset is not None else ''
                data=b''.join(lanes[i] for i in ids)
                indices=' '.join(map(str,ids))
                return f'{op} {operands}{tail}',data,f'perm {operands}, [{indices}], '

            for g in [2,4,8]:
                if g>w:
                    k=g//w
                    yield route(f'rev{8*g}',[j for i in range(0,n,k)
                                              for j in reversed(a[i:i+k])],unary=True)
            for i in range(2):
                yield route(f'uzp{i+1}',(a+b)[i::2])
                yield route(f'zip{i+1}',[j for pair in zip(a,b) for j in pair][i*n:(i+1)*n])
                yield route(f'trn{i+1}',[j for pair in zip(a[i::2],b[i::2]) for j in pair])
            if w==1:
                for i in range(width):
                    yield route('ext',(a+b)[i:i+n],i)
            if w<=4:
                for sign,op in itertools.product(('u','s'),('hadd','hsub','rhadd')):
                    x=[int.from_bytes(v,'little',signed=sign=='s') for v in lanes]
                    def half(v,u):
                        total=v+(-u if op=='hsub' else u)+(op=='rhadd')
                        return (total//2 % (1<<(8*w))).to_bytes(w,'little')
                    word=f'{sign}{op} v2.{t}, v0.{t}, v1.{t}'
                    yield word,b''.join(half(v,u) for v,u in zip(x,x[n:])),word


# @ref LLP 0048.006#trial-and-decision — build the oracle as a
# permutation of arrays of bytes, independently of K and the ISA decoder.
def tuples():
    for width in (8,16):
        for lane,kind in [(1,'b'),(2,'h'),(4,'s'),(8,'d')]:
            for count in range(1,5):
                for fields in ([1,count] if count>1 and width>lane else [1]):
                    size=count*width
                    regs=', '.join(f'v{i}.{width//lane}{kind}' for i in range(32-count,32))
                    data=bytes(range(64))
                    pieces=[data[i:i+lane] for i in range(0,size,lane)]
                    if fields==1:
                        loaded=[data[i:i+width] for i in range(0,size,width)]
                    else:
                        loaded=[b''.join(pieces[j::fields]) for j in range(fields)]
                    registers=[data[i:i+width] for i in range(0,count*16,16)]
                    stored=b''.join(registers)
                    if fields>1:
                        rows=[[v[i:i+lane] for i in range(0,width,lane)] for v in registers]
                        stored=b''.join(x for column in zip(*rows) for x in column)
                    for op,expected in [('ld',b''.join(v.ljust(16,bytes(1)) for v in loaded)),
                                        ('st',stored)]:
                        for post in ['',f', #{size}']:
                            text=f'{op}{fields} {{{regs}}}, [x0]{post}'
                            yield text,expected,text


if sys.argv[1:] not in ([],['--tuples']):
    raise SystemExit('usage: routes.py [--tuples]')
entries=list(tuples() if len(sys.argv)>1 else corpus())
asm='\n'.join(i[0] for i in entries)+'\n'
dump=subprocess.check_output(['llvm-mc','-triple=arm64','-show-encoding'],text=True,input=asm)
words=re.findall(r'encoding: \[(.*?)\]',dump)
assert len(entries)==len(words)==(212 if len(sys.argv)>1 else 114)
for bits,(op,ans,s) in zip(words,entries):
    word=int.from_bytes(bytes(int(i,16) for i in bits.split(',')),'little')
    if s.startswith('perm '):
        # Remove the fixed destination v2 and, for binary routes, source v1.
        s+=f'#0x{word-2-(0 if op.startswith("rev") else 65536):08x}'
    if len(sys.argv)==1:
        ans=ans.ljust(16,bytes(1))
    print(f'{word:08x} {ans.hex()} {s}')
