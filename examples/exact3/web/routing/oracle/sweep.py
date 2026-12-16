"""Run kmutate's standard 40 faults per source. Jobs have disjoint work trees."""
import csv, hashlib, os, subprocess, sys
from pathlib import Path

work=Path(os.environ['TMPDIR'])/'sweep'
work.mkdir(parents=True,exist_ok=True)
os.environ.update(TMPDIR=str(work),WEB_ROUTING_HOME=str(Path.cwd()))
script='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py'
for src in list(map(Path,sys.argv[1:])) or sorted(Path('.').glob('*.lsrk')):
    dest=work/(src.stem+'.tsv')
    cmd=['kmutate',str(src),'--root','.','--jobs',os.environ.get('ROUTING_JOBS','1'),
         '--seed','1','--out',str(dest),'--run',script]
    print(' '.join(cmd),flush=True)
    result=subprocess.run(cmd)
    if result.returncode not in (0,1) or not dest.exists():raise RuntimeError(src)
    with dest.open() as inp: rows=list(csv.DictReader(inp,delimiter='\t'))
    assert rows and all(row['result'] in ('refused','SURVIVED') for row in rows)
    with dest.with_suffix('.pin').open('w') as out:
        print(os.environ['K_PIN'],hashlib.sha256(src.read_bytes()).hexdigest(),file=out)
