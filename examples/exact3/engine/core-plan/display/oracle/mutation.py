"""Run committed packets independently of Cargo and the Rust source tree."""
import sys,os
from pathlib import Path
import shutil
import struct
import subprocess
import check

def packets():
    def le(*words):return struct.pack('<'+'I'*len(words),*words)
    def ints(s):return le(*(int(x) for x in s.split(',') if x))
    from private import cases
    for op,a,t,res,w,b in cases():
        yield le(op,len(a),len(t),res,len(w),len(b))+le(*a)+t+le(*w)+b
    for path in sorted(Path('oracle').glob('*.tsv')):
        for line in path.read_text().splitlines():
            if line.startswith('carried'):
                _,v,result=line.split()
                yield le(0,1,0,int(result),0,0,int(v))
                continue
            op,a,t,res,w,b=line.split('\t')
            a,t,w,b=ints(a),bytes.fromhex(t),ints(w),bytes.fromhex(b)
            yield le(int(op),len(a)//4,len(t),int(res),len(w)//4,len(b))+a+t+w+b

def main():
    data=list(packets())
    raw=b''.join(struct.pack('<I',len(p))+p for p in data)
    (check.WORK/'input').write_bytes(raw)
    source=check.join()+Path('replay.lsrk').read_text()+'''
@export_abi
pub fn cp_display_probe(packet: Slice[u8]) -> bool:
	facets fuel
	if packet.read_u32_le(0)==0: return cp_tier2_carried_style(packet.read_u32_le(24))==(packet.read_u32_le(12)==1)
	return cp_display_case(packet)
'''
    fault = sys.argv[2] if len(sys.argv)>2 else None
    if fault:
        from audit_faults import FAULTS
        old,new=FAULTS[fault]
        if source.count(old)!=1:
            raise ValueError(f"{fault} must change exactly one site")
        source=source.replace(old,new)
    (check.WORK/'probe.lsrk').write_text(source)
    if 'native' in sys.argv:
        check.run(0,check.LASER,'build','probe.lsrk','--dev','--lean','--emit-abi','abi','--static-lib','abi/libprobe.a')
        check.run(0,'clang','-std=c11','-ffp-contract=off','-Iabi',check.ROOT/'oracle/probe.c','abi/libprobe.a','-lm','-o','probe')
        probe = subprocess.run(['./probe'],cwd=check.WORK,input=raw,stderr=subprocess.PIPE)
        if probe.returncode:
            sys.stderr.buffer.write(probe.stderr)
            if fault and probe.returncode==1 and b"rejected (status " in probe.stderr:
                print("0/1 passed")
                raise SystemExit(1)
            probe.check_returncode()
        return
    check.run(0,check.LASER,'build','probe.lsrk','--target=wasm32','--release','--lean','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=131072','-o','probe.wasm')
    print(check.run(0,'node',check.ROOT/'oracle/probe.js'),end='')

if __name__=='__main__':
    try:main()
    finally:shutil.rmtree(check.WORK)
