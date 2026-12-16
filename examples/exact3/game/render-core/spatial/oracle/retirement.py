"""Link the same public producer probe against the stock and adapted crates."""
import json
import os
from pathlib import Path
import subprocess


def exercise(game, work, name):
    report = subprocess.check_output(['cargo','build','--offline','--locked','--message-format=json',
        '-p','exact-game-render-core'],cwd=game,text=True)
    deps = {json.loads(line)['target']['name']: f for line in report.splitlines() if line.startswith('{')
            for f in json.loads(line).get('filenames',[]) if f.endswith(('.rlib','.so','.dylib'))}
    flags = ['-Ldependency='+d for d in sorted({str(Path(f).parent) for f in deps.values()})]
    for lib in ['exact_game_render_core','exact_game_core']:
        flags.extend(['--extern',lib+'='+deps[lib]])
    exe = work/name
    probe = Path(__file__).resolve().parent/'adapter/retirement.rs'
    subprocess.run(['rustc','--edition=2021',probe,*flags,'-L',str(work.parent/'rc-ffi'),
                    '-o',exe],cwd=game,env=dict(os.environ,CARGO_PKG_NAME='spatial-probe'),check=True)
    with (work/(name+'.log')).open('w') as log:
        trace = subprocess.check_output([exe],cwd=game,text=True,stderr=log)
    assert trace.endswith('retry ok\n') and trace.count('keys ')==2
    return trace
