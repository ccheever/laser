"""One file's fixed vectors first, the rest only after a survivor."""
from pathlib import Path
import os,re,subprocess,sys

def run(full=False):
    source=Path('base').read_text()
    file=Path(Path('name').read_text())
    source=source.replace('// MUTATION SLOT',re.sub(r'^from .*$','',file.read_text(),flags=re.M))
    tests=Path('all' if full else 'fixed').read_text()
    count=tests.count('pub fn test_origin_')
    assert count
    Path('trial.lsrk').write_text(source+'\n'+tests.replace('pub fn test_origin_','@export_abi\npub fn test_origin_'))
    build=[os.environ['LASER'],'build','trial.lsrk','--release','--lean','--target=wasm32','-o','trial.wasm']
    if subprocess.call(build): return 1
    return subprocess.call(['node','wasm.js','trial.wasm',str(count)])

if __name__=='__main__':sys.exit(run(sys.argv[1]=='full'))
