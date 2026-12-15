"""One isolated kmutate trial. Input bytes and joined K always come from cwd."""
from pathlib import Path
from pack import compress
import struct, hashlib, lzma, os, re, subprocess, tempfile
cache=Path(os.environ['LASER_CACHE_DIR'])/'gpu-trial'
cache.mkdir(parents=True,exist_ok=True)
def source():
    return b''.join(p.read_bytes() for pattern in Path('sources.order').read_text().split() for p in sorted(Path('.').glob(pattern)))
def unpack(file, dst):
    # Identical committed scene setups need only one import. Use the same
    # continuation packets as the three-arm jobs, preserving every answer.
    digest=hashlib.sha256(file.read_bytes()+Path('oracle/pack.py').read_bytes()+Path(__file__).read_bytes()).hexdigest()
    cached=cache/digest
    if not cached.exists():
        data=lzma.decompress(file.read_bytes())
        if file.name=='vectors.xz':
            i=0
            # Run inexpensive boundary probes before the high-volume sweeps.
            probes=bytearray()
            packed=bytearray()
            group=[]
            while i<len(data):
                kind,n,m=struct.unpack_from('<III',data,i)
                pkt=data[i:i+12+n+m]
                if kind>=4 or (kind==3 and len(pkt)<1024):
                    probes.extend(pkt)
                if kind==3:
                    group.append((i,pkt))
                else:
                    if group:
                        packed.extend(compress(group))
                        group=[]
                    packed.extend(pkt)
                i+=len(pkt)
            packed.extend(compress(group))
            data=probes+packed
        with tempfile.NamedTemporaryFile(dir=cache,delete=False) as tmp:
            tmp.write(data)
        os.replace(tmp.name,cached)
    os.link(cached,dst)
def run(body,root):
    k=root/'device.lsrk'
    k.write_bytes(body)
    subprocess.run([os.environ['LASER'],'build',k,'--dev','--lean','--force-all-checks','--emit-abi',root],check=True,stdout=subprocess.DEVNULL)
    header=(root/'device.h').read_text()
    tests=re.findall(r'uint32_t (laser_test_gd_\w+)\(bool \*out_ret\)',header)
    assert tests
    calls='\n'.join('if ('+f+'(&passed) || !passed) {puts("'+f+'");return 3;}' for f in tests)
    harness=Path('oracle/check.c').read_text().replace('int main(void) {','int main(void) {bool passed=false;\n'+calls)
    (root/'trial.c').write_text(harness)
    subprocess.run(['clang','-std=c11','-ffp-contract=off','trial.c','device.c','-lm','-o','trial'],cwd=root,check=True)
    inputs=Path('oracle/committed')
    for file in inputs.rglob('*.xz'):
        dst=root/file.relative_to(inputs).with_suffix('')
        dst.parent.mkdir(exist_ok=True,parents=True)
        unpack(file,dst)
    return subprocess.run([root/'trial'],cwd=root,timeout=90).returncode
if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=cache) as tmp:
        raise SystemExit(run(source(),Path(tmp)))
