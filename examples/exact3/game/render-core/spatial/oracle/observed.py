"""Original method results that ordinary renderer tests do not expose."""
import json
import os
from pathlib import Path
import shutil
import subprocess

here=Path(__file__).parent
focused={'rc_spatial_keep','rc_spatial_entry','rc_box_union','rc_band_key'}


def build(work,game,stock):
    # Link only the math provider, from the stock Cargo graph.
    env=dict(os.environ,CARGO_TARGET_DIR=str(work.parent),CARGO_PROFILE_RELEASE_LTO='false')
    env.pop('RUSTFLAGS',None)
    env.pop('RUSTDOCFLAGS',None)
    output=subprocess.check_output(['cargo','build','--offline','--locked','--release',
        '--message-format=json','-p','exact-game-render-core'],cwd=stock,text=True,env=env)
    libs={json.loads(s)['target']['name']:f for s in output.splitlines() if s.startswith('{')
          for f in json.loads(s).get('filenames',[]) if f.endswith(('.so','.dylib','.rlib'))}
    flags=['-Ldependency='+d for d in sorted({str(Path(f).parent) for f in libs.values()})]
    flags+=['--extern','exact_game_core='+libs['exact_game_core']]
    shutil.copyfile(here/'adapter/observed.rs',work/'observed.rs')
    for name,tree in [('original',stock),('port',game)]:
        src=tree/'render-core/src'
        text=(src/'spatial.rs').read_text()
        store=(src/'spatial/store.rs').read_text()
        boxes=text[text.index('/// A chunk is usually'):text.index(
            'pub(crate) struct Spatial {' if name=='port' else '#[derive(Default)]\nstruct Pending')]
        keep=text[text.index('    pub fn keep_all'):text.index('    /// Replaces one producer')]
        entry=store[store.index('impl Row {'):store.index('#[cfg(all(test, debug_assertions))]')]
        module=f'#[path="{src}/spatial/geometry.rs"] mod geometry;\nuse geometry::{{Box3,Planes}};\n'
        extra=[]
        if name=='port':
            module+='mod rc_native { include!("witness.rs"); } use crate::rc_native as k;\n'
            extra=['-Lnative='+str(work),'-lstatic=joined']
        (work/'methods.rs').write_text(module+boxes+'impl Renderer {\n'+keep+'}\n'+entry)
        subprocess.run(['rustc','--edition=2021','-O',*flags,work/'observed.rs',*extra,
                        '-o',work/name],cwd=stock,check=True)


def compare(work,game,stock):
    build(work,game,stock)
    def run(name,mode):
        p=subprocess.run([work/name],cwd=work,env=dict(os.environ,RC_CHECK_CALL=mode),
                         stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
        (work/(name+'-'+mode+'.log')).write_text(p.stdout+p.stderr)
        return p
    reference=run('original','trace')
    baseline=run('port','trace')
    assert reference.returncode==baseline.returncode==0 and reference.stdout==baseline.stdout
    for entry in sorted(focused):
        assert 'ENTERED '+entry in baseline.stderr
        skip=run('port',entry)
        assert skip.returncode and 'BYPASSED '+entry in skip.stderr
        replaced=run('port','replace_'+entry)
        assert 'REPLACED '+entry in replaced.stderr and replaced.returncode==0,entry
        # Restoring the true Rust answer after a successful call must
        # defeat the fault. Refuse a witness insensitive to that change.
        assert replaced.stdout!=reference.stdout,entry
    return reference.stdout.splitlines()
