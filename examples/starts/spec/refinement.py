"""Instruction-level validation of stack -> x9 storage refinement.

Proof relation: in the baseline frame, a selected scalar's stack word equals
x9 in the replacement. Undefined before its source initializer. Identical
instructions preserve the relation; paired store/move and load/move steps
preserve values and flags. No calls or other x9 use may occur. Identical byte
lengths preserve all branch destinations. This proves the storage replacement,
not the correctness of the baseline translation of source.
"""
import copy,os,tempfile,subprocess,struct
from lang import Native,Error
from evidence import MachO

def registers(w):
    """Decode register fields only for the baseline emitter's instruction subset."""
    if w&0x7c000000==0x14000000: return []  # B/BL
    if w&0xff000010==0x54000000: return []  # B.cond
    if w&0x7e000000==0x34000000: return [w&31]  # CBZ/CBNZ
    if w&0xfffffc1f==0xd65f0000: return [(w>>5)&31]  # RET
    if w&0x3a000000==0x28000000: return [w&31,(w>>5)&31,(w>>10)&31]  # pair
    if w&0x3b000000==0x39000000: return [w&31,(w>>5)&31]  # unsigned offset
    if w&0x3b200c00==0x38200800: return [w&31,(w>>5)&31,(w>>16)&31]  # indexed
    if w&0x1f000000==0x11000000: return [w&31,(w>>5)&31]  # add/sub immediate
    if w&0x1f800000==0x12800000: return [w&31]  # wide immediate
    if w&0x1f000000 in (0x0a000000,0x0b000000,0x1a000000,0x1b000000):
        return [w&31,(w>>5)&31,(w>>16)&31, (w>>10)&31] if w&0x1f000000==0x1b000000 else [w&31,(w>>5)&31,(w>>16)&31]
    raise Error('unsupported baseline instruction in storage proof: %08x'%w)

def validate(fs,path):
    baseline=copy.deepcopy(fs)
    for f in baseline.values(): f['pins']={}
    asm=Native(baseline).generate()
    with tempfile.TemporaryDirectory(prefix='rill-proof-') as td:
        s=td+'/base.s'; o=td+'/base.o'; open(s,'w').write(asm)
        r=subprocess.run(['clang','-arch','arm64','-c',s,'-o',o],capture_output=True,text=True)
        if r.returncode: raise Error('baseline assembler: '+r.stderr)
        base=MachO(o); actual=MachO(path)
        for name,f in fs.items():
            if not f['pins']: continue
            if f['calls'] or len(f['pins'])!=1: raise Error('unsupported register refinement')
            _,b=base.region('_'+name,'_rill_end_'+name)
            _,a=actual.region('_'+name,'_rill_end_'+name)
            if len(a)!=len(b): raise Error('refinement changes instruction positions')
            slot=next(iter(f['pin_slots'].values()))
            if slot%8 or slot>=32768: raise Error('invalid pinned slot')
            # ARM64 unsigned-scaled stack load/store x10 and ORR MOV aliases.
            load=0xf94003ea|((slot//8)<<10); store=0xf90003ea|((slot//8)<<10)
            to9=0xaa0a03e9; from9=0xaa0903ea; writes=reads=0
            for i in range(0,len(b),4):
                old=struct.unpack_from('<I',b,i)[0]; new=struct.unpack_from('<I',a,i)[0]
                if 9 in registers(old): raise Error('baseline already uses x9')
                if old&0xffc003e0 in (0xf94003e0,0xf90003e0) and ((old>>10)&4095)*8==slot and old not in (load,store): raise Error('unmodelled pinned-slot access')
                if old==load:
                    if new!=from9: raise Error('incorrect x9 read refinement')
                    reads+=1
                elif old==store:
                    if new!=to9: raise Error('incorrect x9 write refinement')
                    writes+=1
                elif old!=new: raise Error('unrelated instruction changed in refinement')
                if old&0xfc000000==0x94000000: raise Error('call crosses x9 proof boundary')
            if not reads or not writes: raise Error('vacant pin demand')
