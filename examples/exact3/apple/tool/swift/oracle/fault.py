"""One scratch mutation, with the rest of the joined graph frozen."""
from pathlib import Path
import os,re,subprocess,sys

name=sys.argv[1]
source=Path('before.txt').read_text()+Path(name).read_text().strip()+Path('after.txt').read_text()
tests=Path('cases.txt').read_text()
Path('trial.lsrk').write_text(source+'\n'+tests)
count=len(re.findall('pub fn test_at_',tests))
assert count>0
subprocess.run([os.environ['LASER'],'build','trial.lsrk','--release','--lean','--target=wasm32',
                '--wasm-ld-arg','-zstack-size=1048576','-o','trial.wasm'],check=True)
subprocess.run(['node','wasm.js','trial.wasm',str(count)],check=True)
