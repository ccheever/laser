"""Reproduce the supplementary fault campaign in a fresh output directory."""
import os, shutil, subprocess, sys
from pathlib import Path

src=Path(__file__).resolve().parents[1]
os.chdir(src)
out=Path(os.environ['PA_AUDIT_DIR']).resolve()
if out==src or src in out.parents:
    raise ValueError('Choose an audit directory outside the checkout')
out.mkdir(parents=True,exist_ok=True)
deps=Path(os.environ.get('PA_LASER_DEPS',Path(shutil.which(os.environ['LASER'])).resolve().parent/'deps'))
pilot=out/'pilot'
command=[os.environ['PA_PILOT_RUSTC'],'--edition=2021','-Ldependency='+str(deps)]
for name in ['laser_syntax','laser_ir','laser_pilot']:
    lib,=deps.glob('lib'+name+'-*.rlib')
    command.extend(['--extern',name+'='+str(lib)])
subprocess.run([*command,'oracle/pilot.rs','-o',pilot],check=True)
os.environ.update(PA_PILOT=str(pilot),PYTHONDONTWRITEBYTECODE='1')
if not sys.argv[1:]: raise SystemExit('specify changed K files')
files=[Path(n) for n in sys.argv[1:]]
for k in files:
    assert k.name.isascii() and k.stem.isidentifier() and k.suffix=='.lsrk'
    table=out/(k.stem+'.tsv')
    if table.exists(): raise FileExistsError(table)
    fast='python3 oracle/mutate.py '+k.name
    result=subprocess.run(['kmutate',k.name,'--root','.','--fast',fast,'--run',fast+' --wasm',
                           '--max','40','--jobs','2','--out',table])
    if result.returncode not in (0,1) or not table.exists() or '\ttimeout\t' in table.read_text():
        raise RuntimeError(k)

    from sweeps import inputs
    pin=os.environ.get('K_PIN') or os.environ['LASER_PIN']
    table.with_suffix('.sha256').write_text(pin+' '+inputs(src,pin)+'\n')
