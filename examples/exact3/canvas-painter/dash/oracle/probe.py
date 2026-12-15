"""One rebuild of the local copy for kmutate. No Rust checkout required."""
import hashlib,lzma,os,shutil
from pathlib import Path

def probe(run,src,work,laser,join,code):
    tests=join('oracle/private')
    names=[line.split('(')[0].split()[-1] for line in tests.splitlines() if line.startswith('pub fn test_')]
    # Invoke exactly the private test functions run in the full three-arm gate.
    checks='\n'.join('    assert!('+name+'().unwrap());' for name in names)
    impl=code+join('oracle/adapter/inspect','oracle/replay')+tests.replace('pub fn test_', '@export_abi\npub fn test_')+join('unit')
    (work/'replay.lsrk').write_text(impl)
    run(0,laser,'build','replay.lsrk','--lean','--release','--owner','DashUnit',
        '--emit-abi','abi','--static-lib','libreplay.a')
    os.environ['DASH_ABI']=str(work/'abi/replay.rs')
    owner=(src/'oracle/owner.rs').read_text().replace('fn main() {','fn main() {\n'+checks)
    (work/'owner.rs').write_text(owner)
    shutil.copyfile(src/'oracle/accept.txt',work/'accept.txt')
    run(0,'rustc','--edition=2021','owner.rs','-L',work,'-lstatic=replay','-o','owner')
    run(0,'./owner')
    run(0,'clang','-Iabi',src/'oracle/replay.c','libreplay.a','-lm','-o','native')
    # Share only decompressed inputs, addressed by the fixture in this copy.
    frozen=src/'oracle/vectors.bin.xz'
    cached=work.parent/('dash-vectors-'+hashlib.sha256(frozen.read_bytes()).hexdigest())
    if not cached.exists():
        temp=work/'input'
        with lzma.open(frozen) as f,temp.open('wb') as out:
            shutil.copyfileobj(f,out)
        temp.replace(cached)
    print(run(0,'./native',stdin=cached).strip())
