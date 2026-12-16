"""Rebuild only the Wasm replay for each independent fault."""
import subprocess,os,re
from pathlib import Path
src=Path('prefix').read_text()+'\n'+'\n'.join(Path(s).read_text() for s in Path('sources.txt').read_text().splitlines())+'\n'+Path('tests').read_text()
names=re.findall(r'^pub fn (test_cl_\w+)\(',src,re.M)
assert names
Path('suite.lsrk').write_text(src.replace('pub fn test_cl_', '@export_abi\npub fn test_cl_'))
flags=[a for name in names+['cl_component_tier_compiles_defs','cl_component_tier_compiles_frames'] for a in ('--wasm-export','laser_'+name)]
subprocess.run([os.environ['LASER'],'build','suite.lsrk','--release','--lean','--target=wasm32',*flags],check=True)
subprocess.run(['node','wasm.js',*names],check=True)
