"""Run kmutate's default sample for every K file, independently of Rust."""
import csv, json, os, subprocess, sys
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from faults import families, inputs, reuse
import check as c

src=Path(__file__).resolve().parents[1]
out=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'lower_values/audit'
out.mkdir(parents=True,exist_ok=True)
env=dict(os.environ,CL_VALUES_DRIVER=str(src/'oracle'),TMPDIR=str(out))
known={tuple(s.split('\t')[:4]) for s in (src/'mutation-survivors.tsv').read_text().splitlines()[1:]}
assert set(families)=={Path(s).stem for s in (src/'sources.txt').read_text().splitlines()}

raw=(src/'oracle/vectors.tsv').read_text()
baseline,digests=inputs(src,c.program(),raw,c.tests(raw),c.replay,c.focus)

def audit(key):
    path=out/(key+'.tsv')
    path.unlink(missing_ok=True)
    # CL_VALUES_FRESH=1 measures every file again on the current compiler.
    if not sys.argv[1:] and not env.get('CL_VALUES_FRESH'):
        previous=reuse(baseline,digests,key,'audit')
        if previous: return previous
    invalid=out/(key+'.invalid')
    invalid.unlink(missing_ok=True)
    run='if [ -n "${CL_VALUES_ENV:-}" ]; then . "$CL_VALUES_ENV"; fi; python3 -B oracle/mutate.py --native '+key
    cmd=['kmutate',key+'.lsrk','--root','.', '--run',run,'--out',str(path)]
    p=subprocess.run(cmd,cwd=src,env=dict(env,CL_VALUES_INVALID=str(invalid)),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (out/(key+'.log')).write_text(p.stdout)
    if invalid.exists(): raise RuntimeError(invalid.read_text())
    if not path.is_file(): raise RuntimeError(p.stdout)
    with path.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
    assert len(rows)==40,key
    refused=sum(r['result']=='refused' for r in rows)
    other=[r for r in rows if r['result']!='refused' and
           (r['result']!='SURVIVED' or tuple(r[k] for k in ('file','line','was','became')) not in known)]
    print(key,refused,'refused,',len(rows)-refused-len(other),'equivalent,',len(other),'unexpected',flush=True)
    return dict(seeded=len(rows),refused=refused,unexpected=other,pin=env["K_PIN"],input_sha256=digests[key],retained=False)

keys=sys.argv[1:] or list(families)
assert set(keys)<=set(families)
with ThreadPoolExecutor(max_workers=int(env.get('CL_VALUES_JOBS',1))) as pool:
    report=dict(zip(keys,pool.map(audit,keys)))
if not sys.argv[1:]: (out/'results.json').write_text(json.dumps(report,indent=2)+'\n')
sys.exit(int(any(r['unexpected'] for r in report.values())))
