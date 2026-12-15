from pathlib import Path
import os,subprocess,re
s=Path(os.environ['LANE_ROOT'])/'scratch'
names=re.findall(r'^pub fn (test_gr_\w+)\(', (s/'test.lsrk').read_text(),re.M)
args=[os.environ['LASER'],'build','test.lsrk','--release','--lean','--target=wasm32']
for name in names:args.extend(['--wasm-export','laser_'+name])
subprocess.run(args,cwd=s,check=True)
subprocess.run(['node','oracle/wasm.js',str(s/'test.wasm'),str(len(names))],check=True)
