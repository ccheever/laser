"""Resample only changed implementations and retain the other pinned samples."""
from pathlib import Path
import collections,csv,json,os,subprocess,sys
from sweep_inputs import read,digest,implementations,snapshot,verify
dest=Path(os.environ['CARGO_TARGET_DIR'])/'cp_rows/sweep'
dest.mkdir(exist_ok=True,parents=True)
fields=['file','line','was','became','result','pin','source_sha256']
os.environ['CP_ROWS_PARENT']=str(Path('..').resolve())
rows=read('oracle/sweep.tsv')
covered={r['file'] for r in rows if r['source_sha256']==digest(r['file'])}
requested={Path(f).stem+'.lsrk' for f in sys.argv[1:]}
selected=requested or (implementations-covered)
assert selected<=implementations
pin=os.environ.get('K_PIN') or os.environ['LASER_COMMIT']
if not selected:
    print(verify(pin))
    sys.exit(0)
for file in sorted(selected):
    name=Path(file).stem
    n=40
    log=dest/(name+'.tsv')
    log.unlink(missing_ok=True)
    env='if test -n "${LANE_ROOT:-}"; then . "$LANE_ROOT/lane-env.sh"; fi; '
    def command(target):
        return env+'python3 -B oracle/mutant.py '+target
    fast=command(name)
    confirm=command('owner' if name in ['index','readers','roots'] else
                    'patch' if name=='patch_store' else
                    'payload' if name=='retained' else name+' confirm')
    result=subprocess.run(['kmutate',file,'--max',str(n),'--jobs','2','--root','.',
                           '--fast',fast,'--run',confirm,'--out',log])
    assert result.returncode in (0,1)
    sample=read(log)
    assert sample and len(sample)<=n,name
    for row in sample:
        assert row['file']==file
        row.update(pin=pin,source_sha256=digest(file))
    rows=[row for row in rows if row['file']!=file]+sample
rows.sort(key=lambda r:r['file'])
with (dest/'sweep.tsv').open('w') as stream:
    w=csv.writer(stream,delimiter='\t',lineterminator='\n')
    w.writerow(fields)
    w.writerows([[row[k] for k in fields] for row in rows])
result=snapshot(dest/'sweep.tsv',pin)
(dest/'sweep-inputs.json').write_text(json.dumps(result,indent=2,sort_keys=True)+'\n')
print(len(rows),dict(collections.Counter(row['result'] for row in rows)))
