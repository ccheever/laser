#!/usr/bin/env python3
"""Compare fresh compiler output to actual linked instructions and call targets."""
import struct, sys, tempfile, re
from pathlib import Path
from native import build, Mach, identity, ROOT
from lang import Error

def check(src,exe):
    linked=Mach(Path(exe).read_bytes())
    if linked.kind!=2: raise Error('destination must be linked executable')
    proof=linked.section('__sprig')
    evidence=linked.bytes(proof,proof['addr'],proof['size'])
    expected_proof=identity(Path(src).read_bytes())
    if len(evidence)%72 or any(not re.fullmatch(b'SPRIG1:[0-9a-f]{64}\\x00',evidence[i:i+72]) for i in range(0,len(evidence),72)) or evidence.count(expected_proof)!=1: raise Error('stale or different source/compiler evidence')
    with tempfile.TemporaryDirectory(prefix='.sprig-check-',dir=ROOT) as td:
        objpath=Path(td)/'fresh.o'; fs=build(src,objpath); obj=Mach(objpath.read_bytes())
        os=obj.section('__text'); ls=linked.section('__text'); rels=obj.relocs(os); checked=0; calls=0
        for f in fs:
            name='_'+f.name; end='__sprig_end_'+f.name
            if name not in linked.syms or end not in linked.syms: raise Error('missing linked symbols for '+f.name)
            a=obj.syms[name]['value']; b=obj.syms[end]['value']; la=linked.syms[name]['value']; lb=linked.syms[end]['value']
            if b<a or lb-la!=b-a or obj.syms[name]['sect']!=obj.sections.index(os)+1 or linked.syms[name]['sect']!=linked.sections.index(ls)+1: raise Error('function layout mismatch '+f.name)
            expected=bytearray(obj.bytes(os,a,b-a)); actual=linked.bytes(ls,la,b-a)
            for off,target in rels:
                oa=os['addr']+off
                if a<=oa<b:
                    if oa+4>b or target not in linked.syms: raise Error('missing call target '+target)
                    pos=oa-a; word=struct.unpack_from('<I',expected,pos)[0]
                    if word!=0x94000000: raise Error('unsupported branch/addend')
                    target_sym=linked.syms[target]
                    if target_sym['sect']!=linked.sections.index(ls)+1: raise Error('call target not linked text')
                    delta=target_sym['value']-(la+pos)
                    if delta%4 or not -(1<<27)<=delta<(1<<27): raise Error('unsupported call distance')
                    struct.pack_into('<I',expected,pos,0x94000000|((delta//4)&0x3ffffff)); calls+=1
            if actual!=expected:
                first=next(i for i,(x,y) in enumerate(zip(actual,expected)) if x!=y)
                raise Error('instruction mismatch in %s at +0x%x; executable was not run'%(f.name,first))
            checked+=len(actual)
        print('VERIFIED: %d functions, %d instruction bytes, %d direct call destinations; source/compiler identity matches'%(len(fs),checked,calls))
if __name__=='__main__':
    try:
        if len(sys.argv)!=3: raise Error('usage: python3 -B check.py source.src linked-executable')
        check(Path(sys.argv[1]),Path(sys.argv[2]))
    except (Error,OSError,ValueError,struct.error,IndexError,UnicodeError) as e: print('check failed: '+str(e),file=sys.stderr); sys.exit(1)
