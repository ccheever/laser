"""One rebuild of the local copy for kmutate. No Rust checkout required."""
import hashlib,lzma,os,shutil,struct
from pathlib import Path

def probe(run,src,work,laser,join,code):
    tests=join('oracle/private')
    names=[line.split('(')[0].split()[-1] for line in tests.splitlines() if line.startswith('pub fn test_')]
    # Invoke exactly the private test functions run in the full three-arm gate.
    checks='\n'.join('    assert!('+name+'().unwrap());' for name in names)
    impl=code+join('oracle/adapter/inspect','oracle/replay')+tests.replace('pub fn test_', '@export_abi\npub fn test_')+join('unit')
    (work/'replay.lsrk').write_text(impl)
    run(0,laser,'build','replay.lsrk','--lean','--release','--owner','DashUnit',
        '--emit-abi','abi')
    run(0,'clang','-O0','-ffp-contract=off','-c','abi/replay.c','-o','replay.o')
    os.environ['DASH_ABI']=str(work/'abi/replay.rs')
    owner=(src/'oracle/owner.rs').read_text().replace('fn main() {','fn main() {\n'+checks)
    (work/'owner.rs').write_text(owner)
    shutil.copyfile(src/'oracle/accept.txt',work/'accept.txt')
    run(0,'rustc','--edition=2021','owner.rs','-C','link-arg=replay.o','-o','owner')
    run(0,'./owner')
    run(0,'clang','-Iabi',src/'oracle/replay.c','replay.o','-lm','-o','native')
    # Share only decompressed inputs, addressed by the fixture in this copy.
    frozen=src/'oracle/vectors.bin.xz'
    cached=work.parent/('dash-vectors-'+hashlib.sha256(frozen.read_bytes()).hexdigest())
    if not cached.exists():
        temp=work/'input'
        with lzma.open(frozen) as f,temp.open('wb') as out:
            shutil.copyfileobj(f,out)
        temp.replace(cached)
    # Reject cheap mismatches first. Every survivor must then pass the
    # entire original stream at O3, including the transition-limit cases.
    small=cached.with_suffix('.small')
    if not small.exists():
        temp=work/'short'
        with cached.open('rb') as f,temp.open('wb') as out:
            while header:=f.read(4):
                size,=struct.unpack('<I',header)
                frame=f.read(size)
                if size<=16500 and struct.unpack_from('<Q',frame,56)[0]<=5000:
                    out.write(header+frame)
        temp.replace(small)
    run(0,'./native',stdin=small)
    run(0,'clang','-O3','-ffp-contract=off','-Iabi',src/'oracle/replay.c','abi/replay.c','-lm','-o','opt')
    print(run(0,'./opt',stdin=cached).strip())
