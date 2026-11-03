#!/usr/bin/env python3
"""[observed] Preservation audit and repository check with an isolated Git index."""
import ctypes
import datetime
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

ROOT = Path(__file__).resolve().parent.parent
RAW = ROOT/'raw/ck1k'

def command(argv, env=None):
    return subprocess.run(argv,cwd=ROOT,env=env,text=True,
                          stdout=subprocess.PIPE,stderr=subprocess.STDOUT)

before=json.loads((RAW/'existing-inputs-before.json').read_text())
changed=[]
for name,old in before.items():
    p=ROOT/name
    if not p.exists(): changed.append({'path':name,'reason':'missing'}); continue
    now={'size':p.stat().st_size,'mtime_ns':p.stat().st_mtime_ns}
    if now != old: changed.append({'path':name,'before':old,'after':now})
assert not changed, changed[:10]

ledger=[]
for p in RAW.glob('*.json'):
    try: d=json.loads(p.read_text())
    except json.JSONDecodeError: continue
    if isinstance(d,dict) and 'command' in d and 'start' in d:
        d['metadata_file']=str(p.relative_to(ROOT))
        if 'rc' not in d: d['outcome']='interrupted; no final measurement'
        ledger.append(d)
ledger.sort(key=lambda d:d['start']['utc'])
(RAW/'command-ledger.json').write_text(json.dumps(ledger,indent=2)+'\n')

peak=0
for p in RAW.glob('*.rss.jsonl'):
    for line in p.read_text().splitlines():
        try: peak=max(peak,json.loads(line).get('rss_bytes',0))
        except json.JSONDecodeError: pass
assert peak < 40e9,peak

# [observed] Only the temporary index/object store is mutated by Git.
objects=command(['git','rev-parse','--path-format=absolute','--git-path','objects']).stdout.strip()
(RAW/'check-objects').mkdir(exist_ok=True)
env={**os.environ,'GIT_INDEX_FILE':str(RAW/'check.index'),
     'GIT_OBJECT_DIRECTORY':str(RAW/'check-objects'),
     'GIT_ALTERNATE_OBJECT_DIRECTORIES':objects,'GIT_OPTIONAL_LOCKS':'0'}
operations=[['git','read-tree','HEAD'],
            ['git','add','--','showcase/checking/KERNEL-1K.md','validator-diag1k'],
            ['git','diff','--cached','--check'],['npm','run','check']]
results=[]
for i,argv in enumerate(operations):
    began=time.monotonic(); p=command(argv,env)
    name='check-final.log' if argv[0]=='npm' else f'check-git-{i}.log'
    (RAW/name).write_text(p.stdout)
    results.append({'argv':argv,'rc':p.returncode,'seconds':time.monotonic()-began,'log':name})
    print(argv,p.returncode,round(results[-1]['seconds'],3),flush=True)
    if p.returncode:
        print(p.stdout,flush=True)
        raise SystemExit(p.returncode)

outside=command(['git','diff','--name-only','--',*[p.name for p in ROOT.glob('validator*')
                if p.is_dir() and p.name!='validator-diag1k']])
assert outside.returncode==0 and not outside.stdout.strip(),outside.stdout
LIB=ctypes.CDLL('/usr/lib/libproc.dylib')
active=[]
for d in ledger:
    pid=d.get('guard_pid_recorded_at_launch')
    if pid:
        buf=ctypes.create_string_buffer(4096)
        if LIB.proc_pidpath(pid,buf,4096)>0:
            active.append({'pid':pid,'executable':buf.value.decode(errors='replace')})
assert not active,active
hashes={str(p.relative_to(ROOT)):hashlib.sha256(p.read_bytes()).hexdigest()
        for p in (ROOT/'validator-diag1k').rglob('*') if p.is_file()
        and '.lake' not in p.parts and '__pycache__' not in p.parts}
hashes['showcase/checking/KERNEL-1K.md']=hashlib.sha256((ROOT/'showcase/checking/KERNEL-1K.md').read_bytes()).hexdigest()
result={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),
        'preserved_source_and_olean_inputs':len(before),'changed_inputs':changed,
        'peak_own_sampled_tree_gb':peak/1e9,'measurement_commands':len(ledger),
        'successful_kernel_measurements':sum('kernel_s' in d and d.get('rc')==0 for d in ledger),
        'active_recorded_guard_pids':active,'outside_validator_diff':outside.stdout,
        'checks':results,'environment':{k:env[k] for k in ['GIT_INDEX_FILE','GIT_OBJECT_DIRECTORY','GIT_ALTERNATE_OBJECT_DIRECTORIES']},
        'node':command(['node','--version']).stdout.strip(),
        'python':command(['python3','--version']).stdout.strip(),
        'source_sha256':hashes}
(RAW/'validation.json').write_text(json.dumps(result,indent=2)+'\n')
print('preserved',len(before),'inputs; peak own GB',round(peak/1e9,3),flush=True)
