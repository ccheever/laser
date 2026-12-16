"""Run only the three ignored release measurements with the scratch adapter."""
from artifacts import artifacts
from pathlib import Path
import os
import subprocess as sp

out=Path.cwd()
game=out/'integrated/game'
env=os.environ.copy()
env.update(PAGES_ABI=str(out/'pages/live_pages.rs'), USERS_ABI=str(out/'users/live_users.rs'),RUN_ABI=str(out/'runs/live_run.rs'), NOTIFICATIONS_ABI=str(out/'notify/notifications.rs'), CARGO_TARGET_DIR=str(out/'adapter-target'), FRAME_ABI=str(out/'abi/frames.rs'),
           CARGO_ENCODED_RUSTFLAGS=f'-Lnative={out}')
cargo=sp.check_output(['cargo','build','--offline','--locked','--release','-p','exact-game-core',
                          '--message-format=json'],cwd=game,env=env,text=True)
core_lib,libs=artifacts(cargo,'exact-game-core')
env['CARGO_PKG_NAME']='exact-game-core'
source=out/'measurements.rs'
source.write_text(''.join(f'#[path="{game}/core/tests/{module}.rs"]\nmod {module};\n'
                          for module in ['gather','present_cost','present_fixes']))
sp.run(['rustc','--test','--edition=2021','-O','-Coverflow-checks=yes','-Adead_code',
        '--extern',core_lib,
        *libs, f'-Lnative={out}',source,'-o',out/'measurements'],cwd=game,env=env,check=True)
with (out/'measurements.log').open('w') as stream:
    sp.run([out/'measurements','--ignored','--test-threads=1','--nocapture'],cwd=game,
           env=env,stdout=stream,stderr=sp.STDOUT,check=True)
print((out/'measurements.log').read_text())
