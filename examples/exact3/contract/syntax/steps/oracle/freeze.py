"""Pin Rust answers and validated K wire images separately."""
from pathlib import Path
import zlib,hashlib,sys
def sha(data):return hashlib.sha256(data).hexdigest()
here=Path(__file__).parent
files=['inputs.bin','cases.bin','expected.out','stock.out','probes.out','calls.bin']
def snapshot():
    return ''.join(f'{sha(Path(p).read_bytes())}  {p}\n' for p in files)
if __name__=='__main__':
    save=sys.argv[1:]==['record']
    for p in ('expected.out','probes.out','calls.bin'):
        path=here/(p+'.zlib')
        data=Path(p).read_bytes()
        if save:path.write_bytes(zlib.compress(data,9))
        assert zlib.decompress(path.read_bytes())==data,p
    sums=here/'answers.sha256'
    if save:sums.write_text(snapshot())
    assert snapshot()==sums.read_text(),snapshot()
    Path("answers.sha256").write_text(snapshot())
    print(snapshot(),end='')

    folder=Path("extra")
    for p in ("cases.bin", "expected.out", "calls.bin"):
        data=(folder/p).read_bytes()
        path=here/("extra-"+p+".zlib")
        if save:path.write_bytes(zlib.compress(data,9))
        assert zlib.decompress(path.read_bytes())==data,p
