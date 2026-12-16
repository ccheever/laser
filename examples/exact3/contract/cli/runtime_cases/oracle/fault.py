"""One isolated replay from frozen Rust results, including the Wasm status."""
from pathlib import Path
import os,re,subprocess,sys
src=Path('header').read_text()+Path('body.lsrk').read_text()+Path('tests').read_text()
Path('case.lsrk').write_text(src)
exports=re.findall(r'^pub fn (test_cli_runtime_cases_\w+)\(',src,re.M)
laser=os.environ['LASER']
cmd=[laser,'build','case.lsrk','--release','--lean','--target=wasm32','-o','out.wasm']
for e in exports: cmd.extend(['--wasm-export','laser_'+e])
if subprocess.call(cmd): sys.exit(1)
r=subprocess.run(['node','wasm.js','out.wasm'],text=True,stdout=subprocess.PIPE)
if r.returncode or int(r.stdout)!=len(exports): sys.exit(1)
if 'full' in sys.argv:
    sys.exit(subprocess.call([laser,'test','case.lsrk','--json']))
