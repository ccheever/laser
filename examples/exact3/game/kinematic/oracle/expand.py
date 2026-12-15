"""Run the vendored math lane's K shader expander for its vector module."""
from pathlib import Path
import os,subprocess
s=Path(os.environ['S'])
v=Path.cwd()/'vendor/math'
game=Path(os.environ['LANE_ROOT'],'rust/game')
src=(game/'core/src/sampling.rs').read_text()
(s/'tokens.rs').write_text((v/'tokens.rs').read_text()+src[src.index('exact_game_math::shader_fns!'):].replace('exact_game_math::shader_fns!', 'shader_fns!'))
subprocess.run(['rustc','--edition=2021',s/'tokens.rs','-o',s/'tokens'],cwd=game,check=True)
(s/'sampling.def').write_bytes(subprocess.check_output([s/'tokens'],cwd=s))
parts=['game-data/text','game-data/digest','game-data/codec','types','shader_fns','shaders/expand']
(s/'expand.lsrk').write_text('\n'.join((v/(p+'.lsrk')).read_text() for p in parts))
subprocess.run([os.environ['LASER'],'build','expand.lsrk','--lean','--release','--target=wasm32','-o','expand.wasm'],cwd=s,check=True,stdout=subprocess.DEVNULL)
subprocess.run(['node',v/'shaders/build.mjs'],cwd=s,check=True)
