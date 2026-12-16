"""Compare foreign closure polling, re-registration, drops and unwind."""
from pathlib import Path
import json
import os
import shutil
import subprocess

def check(work,rust,tree,target,adapter):
    stage=(rust/'game/render-core/tests/shelf_waits.rs').read_text().split('struct Waiter')[0]
    (work/'stage.rs').write_text(stage.replace('//!','//',1))
    shutil.copyfile(Path(__file__).with_name('lifecycle.rs'),work/'lifecycle.rs')
    traces=[]
    for label,base,dest in [('stock',rust,target),('joined',tree,adapter)]:
        env=dict(os.environ,CARGO_TARGET_DIR=str(dest),CARGO_PKG_NAME='exact-game-render-core')
        if label=='stock':
            env['RUSTFLAGS']=env.get('RUSTFLAGS','').replace(' -L'+str(target/'rc-ffi'),'')
        out=subprocess.check_output(['cargo','build','--release','--offline','--locked','--message-format=json',
            '-p','exact-game-render-core','-p','exact-game-2d'],cwd=base/'game',env=env,text=True)
        libraries={json.loads(line)['target']['name']:path for line in out.splitlines()
                   for path in json.loads(line).get('filenames',[]) if path.endswith(('.rlib','.so','.dylib'))}
        flags=['-Ldependency='+str(d) for d in sorted({Path(p).parent for p in libraries.values()})]
        for name in ['exact_game_core','exact_game_render_core','exact_gpu_device']:
            flags.extend(['--extern',name+'='+libraries[name]])
        if label=='joined':
            flags+=['-L'+str(target/'rc-ffi')]
        exe=work/('lifetime-'+label)
        subprocess.run(['rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,work/'lifecycle.rs','-o',exe],
                       cwd=base/'game',env=env,check=True)
        traces.append(subprocess.check_output([exe],cwd=work,env=env,text=True))
        (work/(label+'.trace')).write_text(traces[-1])
    assert traces[0]==traces[1],traces
    assert traces[0]==Path(__file__).with_name('lifecycle.txt').read_text()
    return len(traces[0].splitlines())
