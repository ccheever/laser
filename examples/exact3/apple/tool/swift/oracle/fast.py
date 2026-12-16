"""Use the file's fixed Rust answers before running the three native arms."""
from pathlib import Path
import os, subprocess, sys
name=sys.argv[1]
src=Path('before.txt').read_text()+Path(name).read_text().strip()+Path('after.txt').read_text()
tests=Path('cases.txt').read_text()
Path('trial.lsrk').write_text(src+'\n'+tests)
count=tests.count('pub fn test_at_')
assert count>0
laser=os.environ['LASER']
if len(sys.argv)==2:
    subprocess.run([laser,'build','trial.lsrk','--dev','--lean','--target=wasm32',
                    '--wasm-ld-arg','-zstack-size=1048576','-o','trial.wasm'],check=True)
    subprocess.run(['node','wasm.js','trial.wasm',str(count)],check=True)
else:
    env=dict(os.environ)
    if env.get('AT_SDKROOT'):env['SDKROOT']=env['AT_SDKROOT']
    subprocess.run([laser,'test','trial.lsrk','--pilot-fuel','200000000','--json'],env=env,check=True)
