"""Narrow independent source/ARM64 logical-operation correspondence rule.

No emitter tables, reference execution, workload names or byte fingerprints.
The source walker and decoder deliberately cover only logical primitives.
"""
import struct
from lang import Error

def requested(body):
    out=[]
    def expr(e):
        k=e[0]
        if k=='un':
            expr(e[2])
            if e[1]=='~': out.append('not')
        elif k=='bin':
            expr(e[2]); expr(e[3])
            op={'&':'and','|':'or','^':'xor','&&':'and','||':'or'}.get(e[1])
            if op: out.append(op)
        elif k=='load': expr(e[2])
        elif k=='call':
            for a in e[2]: expr(a)
        elif k not in ('num','var'): raise Error('unsupported expression in meaning rule')
    def block(ss):
        for s in ss:
            k=s[0]
            if k in ('let','set'): expr(s[2])
            elif k=='store': expr(s[2]); expr(s[3])
            elif k=='return': expr(s[1])
            elif k=='view': expr(s[3]); expr(s[4])
            elif k=='split': expr(s[2])
            elif k in ('if','while'): expr(s[1]); block(s[2]); block(s[3])
            else: raise Error('unsupported statement in meaning rule')
    block(body)
    return out

def validate(fs,image):
    for name,f in fs.items():
        _,code=image.region('_'+name,'_rill_end_'+name)
        if len(code)%4: raise Error('unaligned meaning region')
        found=[]
        for off in range(0,len(code),4):
            w=struct.unpack_from('<I',code,off)[0]
            if w&0x1f000000!=0x0a000000: continue
            rd=w&31; rn=(w>>5)&31; rm=(w>>16)&31
            opc=(w>>29)&3; invert=(w>>21)&1
            # ORR Rd, ZR, Rm is a register move, including ABI w32 moves.
            if opc==1 and not invert and rn==31 and w&0x00c0fc00==0: continue
            if not w>>31 or w&0x00c0fc00: raise Error('unsupported logical instruction in '+name)
            if opc==1 and invert and (rd,rn,rm)==(10,31,10): found.append('not')
            elif not invert and opc<3 and (rd,rn,rm)==(10,10,11): found.append(('and','or','xor')[opc])
            else: raise Error('unsupported logical operands in '+name)
        if found!=requested(f['body']):
            raise Error('source/machine logical meaning mismatch in '+name)
