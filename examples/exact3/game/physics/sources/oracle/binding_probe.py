"""A full binding adapter fault must differ from the unmodified Rust call."""
from pathlib import Path
import os,shutil,subprocess
from overlay import root

def observe(game,run,skip=False):
    examples=game/'physics/3d/examples'
    examples.mkdir(exist_ok=True)
    path=examples/'ps_binding.rs'
    if not path.exists(): shutil.copyfile(root/'binding_probe.rs',path)
    if skip: os.environ['PS_SKIP']='ps_check_binding'
    try:
        output=run('cargo','run','--offline','--locked','--profile','test','-p','exact-game-physics-3d','--example','ps_binding',cwd=game)
    finally:
        os.environ.pop('PS_SKIP',None)
    lines=output.splitlines()
    start=next(i for i,line in enumerate(lines) if line.startswith('valid '))
    observed=dict(line.split(' ',1) for line in lines[start:])
    assert observed['valid']=='Ok(())'
    return observed
