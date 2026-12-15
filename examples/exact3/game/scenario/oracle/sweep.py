"""Run kmutate on the production files. Output lives outside the working copy."""
import os, subprocess, sys
from pathlib import Path
out=Path(os.environ['TMPDIR'])/'seeds'
out.mkdir(exist_ok=True)
for name in sys.argv[1:] or Path('modules').read_text().split():
    if name.startswith('vendor/'): continue
    path=out/(name.replace('/','-')+'.tsv')
    path.unlink(missing_ok=True)
    command='if [ -n "$SCENARIO_SHELL_INIT" ]; then . "$SCENARIO_SHELL_INIT" || exit 1; fi; exec python3 oracle/seed.py '+name
    print(name,flush=True)
    result=subprocess.run(['kmutate',name,'--root','.', '--run',command, '--jobs',os.environ.get('KMUTATE_JOBS','2'),'--out',path])
    if result.returncode not in (0,1): result.check_returncode()
    if not path.exists(): raise RuntimeError('missing results for '+name)
