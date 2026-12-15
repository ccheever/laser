"""Run the vendored math lane's K shader expander for its vector module."""
from pathlib import Path
import os,subprocess
s=Path(os.environ['S'])
v=Path.cwd()/'vendor/math'
parts=['game-data/text','game-data/digest','game-data/codec','types','shader_fns','shaders/expand']
(s/'expand.lsrk').write_text('\n'.join((v/(p+'.lsrk')).read_text() for p in parts))
subprocess.run([os.environ['LASER'],'build','expand.lsrk','--lean','--release','--target=wasm32','-o','expand.wasm'],cwd=s,check=True,stdout=subprocess.DEVNULL)
subprocess.run(['node',v/'shaders/build.mjs'],cwd=s,check=True)
assert (s/'definitions.lsrk').read_bytes()==Path('definitions.lsrk').read_bytes()
