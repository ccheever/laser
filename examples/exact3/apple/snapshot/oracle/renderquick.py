"""Single document from the unmodified Rust capture, plus private loan failures."""
from pathlib import Path
import os,subprocess,sys
import program,render
source='from "probe.lsrk" import AppleProbe\n'+program.source()+'\n'+Path('render.lsrk').read_text()+'\n'+render.tests()
Path('small.lsrk').write_text(source)
subprocess.run([os.environ['LASER'],'build','small.lsrk','--target=wasm32','--release','--lean','-o','small.wasm'],check=True)
assert int(subprocess.check_output(['node','wasm.js','small.wasm'],text=True))==1
if len(sys.argv)>1:
    subprocess.run([os.environ['LASER'],'test','small.lsrk','--pilot-fuel','200000000','--native-timeout-ms','3600000'],check=True)
