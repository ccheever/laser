"""Seed one fault at a time in a disposable, self-contained K source set."""
from collections import Counter
from pathlib import Path
import csv
import json
import hashlib
import fcntl
import os
import re
import shlex
import shutil
import subprocess
import sys

work = Path(os.environ['TMPDIR']).parent/'audit'
work.mkdir(parents=True,exist_ok=True)
# Two runs sharing a target may reuse trials but must never overwrite
# one another's active kmutate input directory.
lock=(work/'audit.lock').open('a')
fcntl.flock(lock,fcntl.LOCK_EX)
root = work/'inputs'
root.mkdir(parents=True,exist_ok=True)
sources = Path('order').read_text().split()
for name in sources:
    (root/name).parent.mkdir(exist_ok=True)
    shutil.copyfile(name,root/name)
env = dict(os.environ, WEB_FILES=' '.join(sources), WEB_MUTATE=str(Path('oracle/mutate.py').resolve()))
cache = work/'trials'
cache.mkdir(exist_ok=True)
env['WEB_TRIALS'] = str(cache)
results = {}
previous = json.loads(Path('oracle/prior-mutations.json').read_text())
with Path('oracle/prior-mutations.tsv').open() as saved:
    samples=list(csv.DictReader(saved,delimiter='\t'))
retained=set()
(work/'counts.json').unlink(missing_ok=True)
for name in sources:
    if name.startswith('vendor/'):
        continue
    if sys.argv[1:] and name not in sys.argv[1:]:
        continue
    digest = hashlib.sha256(Path(name).read_bytes()).hexdigest()
    from mutate import subset
    from replay import tests
    code=subset('\n'.join(Path(p).read_text() for p in sources),tests(),name,Path(name).read_text())
    identity = hashlib.sha256(os.environ['K_PIN'].encode()+code.encode())
    for vendor in sorted(Path('vendor/base').rglob('*.lsrk')):
        identity.update(vendor.read_bytes())
    prior=previous.get(name,{})
    if (not sys.argv[1:] and prior.get('sha256')==digest and prior.get('pin')==os.environ['K_PIN']
            and prior.get('inputs_sha256')==identity.hexdigest()):
        rows=[r for r in samples if r['file']==name]
        counts=Counter(r['result'] for r in rows)
        assert counts and not counts.keys()-{'refused','SURVIVED'}
        assert all(counts[k]==prior.get(k,0) for k in ('refused','SURVIVED'))
        retained.add(name)
        results[name]=dict(prior,retained=True)
        print('Unchanged',name,previous[name]['pin'],counts,flush=True)
        continue
    output = work/(name+'.tsv')
    env['WEB_FILE']=name
    limit = 10000 if name in ['census.lsrk','admission.lsrk','common.lsrk','quote.lsrk','groups.lsrk'] else 45
    command = 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B "$WEB_MUTATE"'
    cmd = ['kmutate',str(root/name),'--root',str(root),'--run',command,'--max',str(limit),
           '--jobs',os.environ.get('WEB_MUTATION_JOBS','2'),'--seed','7','--timeout','600','--out',str(output)]
    label = shlex.join(cmd).replace(str(work),'$WORK/audit')
    print(label,flush=True)
    p = subprocess.run(cmd,capture_output=True,text=True,env=env)
    log = p.stdout+p.stderr
    (work/(name+'.log')).write_text(log)
    match = re.search(r'(\d+) possible faults, trying (\d+); unchanged copy passed',log)
    if p.returncode not in (0,1) or not match:
        raise RuntimeError(log[-1200:])
    with output.open() as f:
        rows = list(csv.DictReader(f,delimiter='\t'))
    counts = Counter(r['result'] for r in rows)
    assert len(rows)==int(match[2]) and rows
    assert not counts.keys()-{'refused','SURVIVED'},counts
    results[name] = dict(counts,sha256=digest,inputs_sha256=identity.hexdigest(),tests=code.count('pub fn test_web_'),pin=os.environ['K_PIN'],possible=int(match[1]),command=label)
    print(name,counts,flush=True)
    (work/'counts.json').write_text(json.dumps(results,indent=2)+'\n')

def signature(row):
    return tuple(row[key] for key in ('file','line','class','was','became'))


with Path('mutation-survivors.tsv').open() as f:
    allowed = Counter(signature(r) for r in csv.DictReader(f,delimiter='\t'))
(work/'counts.json').write_text(json.dumps(results,indent=2)+'\n')
for name in results:
    if name in retained:
        rows=[r for r in samples if r['file']==name]
    else:
        with (work/(name+'.tsv')).open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
    observed=Counter(signature(r) for r in rows if r['result']=='SURVIVED')
    if observed-allowed:
        raise RuntimeError(f'Unexpected mutation survivors: {observed-allowed}')
