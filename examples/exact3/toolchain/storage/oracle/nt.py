"""Exercise the unchanged NT bodies on shared, portable path spellings."""
from pathlib import Path
import os, subprocess, tempfile, shutil, hashlib

here = Path(__file__).resolve().parent

def extract(file, signature):
    text = (Path(os.environ['RUST_TREE'])/'toolchain/src'/file).read_text()
    start = text.index(signature)
    return text[start:text.index('\n}',start)+2]+'\n'

def probe(work):
    code = extract('local_windows.rs','fn text(')
    code += extract('local_windows.rs','pub(crate) fn root(')
    code += extract('cache_windows.rs','fn parent(')
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        d = Path(tmp)
        shutil.copyfile(work/'xtc.rs', d/'xtc.rs')
        code += (here/'nt.rs').read_text()
        (d/'nt.rs').write_text(code)
        subprocess.run(['rustc','--edition=2021','nt.rs','-L','..','-l','static=storage'],cwd=d,check=True)
        result = subprocess.check_output(['./nt'],cwd=d,text=True)
        counts = dict((name,int(n)) for name,n in (line.split() for line in result.splitlines()))
        assert counts['roots']>=1000 and counts['parents']>=1000
        return dict(pairs=counts,source=hashlib.sha256(code.encode()).hexdigest())

if __name__=='__main__':
    print(probe(Path(os.environ['CARGO_TARGET_DIR'])/'xtc/storage'))
