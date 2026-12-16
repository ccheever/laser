"""Build a probe once against this checkout's pinned Laser libraries."""
import json,os,subprocess
from pathlib import Path

def build(directory):
    manifest=Path('../../../../Cargo.toml').resolve(strict=True)
    output=subprocess.check_output(['cargo','build','--locked','--offline','--release',
        '--manifest-path',manifest,'--target-dir',directory/'pilot-target',
        '-p','laser-pilot','-p','laser-verify','--message-format=json'],
        env=dict(os.environ,CARGO_PROFILE_RELEASE_LTO='false'),text=True)
    files={row['target']['name']:Path(p) for row in map(json.loads,output.splitlines())
           for p in row.get('filenames',[]) if p.endswith('.rlib')}
    args=['--extern='+n+'='+str(files[n]) for n in ('laser_syntax','laser_ir','laser_pilot','laser_verify')]
    paths=sorted({f.parent for f in files.values()})
    subprocess.run(['rustc','--edition=2021','-O','oracle/pilot.rs',*args,
        *['-Ldependency='+str(p) for p in paths],'-o',directory/'pilot'],check=True)

if __name__=='__main__':
    build(Path(os.environ['TMPDIR']))
