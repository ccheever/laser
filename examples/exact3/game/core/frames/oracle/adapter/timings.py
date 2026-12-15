"""Run only the three ignored release measurements with the scratch adapter."""
import json
from pathlib import Path
import os
import subprocess as sp

out=Path.cwd()
game=out/'integrated/game'
env=os.environ.copy()
env.update(CARGO_TARGET_DIR=str(out/'adapter-target'), FRAME_ABI=str(out/'abi/frames.rs'),
           CARGO_ENCODED_RUSTFLAGS=f'-Lnative={out}')
artifacts=sp.check_output(['cargo','build','--offline','--locked','--release','-p','exact-game-core',
                          '--message-format=json'],cwd=game,env=env,text=True)
libs=sorted({f'-Ldependency={Path(f).parent}' for row in artifacts.splitlines()
             for f in json.loads(row).get('filenames',[])})
env['CARGO_PKG_NAME']='exact-game-core'
source=out/'measurements.rs'
source.write_text(''.join(f'#[path="{game}/core/tests/{module}.rs"]\nmod {module};\n'
                          for module in ['gather','present_cost','present_fixes']))
sp.run(['rustc','--test','--edition=2021','-O','-Coverflow-checks=yes','-Adead_code',
        '--extern',f'exact_game_core={out}/adapter-target/release/libexact_game_core.rlib',
        *libs, f'-Lnative={out}',source,'-o',out/'measurements'],cwd=game,env=env,check=True)
with (out/'measurements.log').open('w') as stream:
    sp.run([out/'measurements','--ignored','--test-threads=1','--nocapture'],cwd=game,
           env=env,stdout=stream,stderr=sp.STDOUT,check=True)
print((out/'measurements.log').read_text())
