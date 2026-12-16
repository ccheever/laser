"""Sweep only named, changed files. The regular check validates the ledger."""
import csv, hashlib, os, subprocess, sys
from pathlib import Path

work=Path(os.environ['TMPDIR'])/'sweep'
work.mkdir(parents=True,exist_ok=True)
os.environ.update(TMPDIR=str(work),WEB_ROUTING_HOME=str(Path.cwd()))
script='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py'
if not sys.argv[1:]: raise SystemExit('Specify the changed implementation files')
for src in map(Path,sys.argv[1:]):
    assert src in Path('.').glob('*.lsrk')
    os.environ['ROUTING_FOCUS']=src.name
    dest=work/(src.stem+'.tsv')
    cmd=['kmutate',str(src),'--root','.','--jobs',str(min(2,int(os.environ.get('ROUTING_JOBS','1')))),
         '--max','40','--seed','1','--out',str(dest),'--fast',script+' fast','--run',script]
    print(' '.join(cmd),flush=True)
    result=subprocess.run(cmd)
    if result.returncode not in (0,1) or not dest.exists():raise RuntimeError(src)
    with dest.open() as inp: rows=list(csv.DictReader(inp,delimiter='\t'))
    assert len(rows)==40 and all(row['result'] in ('refused','SURVIVED') for row in rows)
    with dest.with_suffix('.pin').open('w') as out:
        print(os.environ['K_PIN'],hashlib.sha256(src.read_bytes()).hexdigest(),file=out)
