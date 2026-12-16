"""Run kmutate on the production files. Output lives outside the working copy."""
import os, re, subprocess, sys
from pathlib import Path
from base import snapshots
snapshots()
out=Path(os.environ['TMPDIR'])/'seeds'
out.mkdir(exist_ok=True)
files=Path('modules').read_text().split()
for name in sys.argv[1:] or sorted(files,key=lambda n:n!='feedback.lsrk'):
    if name.startswith('vendor/'): continue
    path=out/(name.replace('/','-')+'.tsv')
    path.unlink(missing_ok=True)
    fast='if [ -n "$SCENARIO_SHELL_INIT" ]; then . "$SCENARIO_SHELL_INIT" || exit 1; fi; exec python3 oracle/seed.py '+name
    command=fast+' native'
    print(name,flush=True)
    result=subprocess.run(['kmutate',name,'--root','.', '--fast',fast,'--run',command,'--max','40','--jobs',str(max(1,min(2,int(os.environ.get('KMUTATE_JOBS','2'))))),'--out',path],
                          stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(result.stdout,flush=True)
    attempted=re.search(r'possible faults, trying (\d+); unchanged copy passed',result.stdout)
    assert attempted and re.search(r': '+attempted[1]+r' seeded, ',result.stdout),name
    path.with_suffix('.count').write_text(attempted[1]+'\n')
    if result.returncode not in (0,1): result.check_returncode()
    if not path.exists(): raise RuntimeError('missing results for '+name)
