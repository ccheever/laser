from pathlib import Path
import os, shutil,sys
from check import here,work,env,run
sys.path.insert(0,str(here/'adapter'))
from install import install
def overlay(tree,name):
    path=work/name
    if path.exists(): shutil.rmtree(path)
    shutil.copytree(tree,path,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    return path
def harvest(tree):
    path=overlay(tree,'reference')
    install(path/'contract/lower/src',True,True)
    trace=work/'observed'
    trace.unlink(missing_ok=True)
    env.update(CL_TRACE=str(trace),CARGO_PROFILE_DEV_DEBUG='0',RUST_TEST_THREADS='2')
    result=run('harvest','cargo','test','--offline','--locked','-p','contract-lower',cwd=path)
    raw='\n'.join(sorted(set(trace.read_text().splitlines())))+'\n'
    return raw,result
if __name__=='__main__':
    raw,result=harvest(Path(env.get('RUST_TREE') or Path(env['LANE_ROOT'])/'rust'))
    (work/'test.tsv').write_text(raw)
    print(len(raw.splitlines()))

def packets(raw,batch=8):
    import struct,collections
    from check import lit
    groups=collections.defaultdict(list)
    for line in raw.splitlines():
        op,packet,answer=line.split('\t')
        b=bytes.fromhex(answer)
        assert len(b)<=4096
        groups[op].append(bytes([int(op)])+bytes.fromhex(packet)+struct.pack('<I',len(b))+b)
    code=''
    for op,rows in groups.items():
        for i in range(0,len(rows),batch):
            blob=b''.join(rows[i:i+batch])
            code+=f'\npub fn test_cl_controls_op_{op}_{i}() -> bool:\n  facets no_gc, fuel\n  return cl_controls_packets({lit(blob.hex())})\n'
    return code
