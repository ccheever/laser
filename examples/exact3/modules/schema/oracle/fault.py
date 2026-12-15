"""Replay committed answers against a kmutate copy, without Rust or vector regeneration."""
import hashlib, json, os, re, subprocess, sys
from pathlib import Path
from selection import select

from replay import join, replay
limits = Path('oracle/boundaries.lsrk').read_text()
paths = Path('oracle/order').read_text().splitlines()
body = join(paths)
orig = Path(os.environ['SCHEMA_ORIGINAL'])
before = join([orig / p for p in paths])
vectors = Path('oracle/vectors.jsonl').read_bytes()
cases = [json.loads(row) for row in vectors.splitlines()]
laser = os.environ['LASER']
cache = Path(os.environ['SCHEMA_CACHE'])
cache.mkdir(exist_ok=True)
key = hashlib.sha256(before.encode()+vectors+Path(laser).read_bytes()+Path('oracle/replay.py').read_bytes()+limits.encode()).hexdigest()
baseline = cache/key

def trial(source, jobs, extra=''):
    tests = [replay(i,row) for i,row in enumerate(cases) if row[0] in jobs]
    count = len(tests)+extra.count('pub fn test_ms_limit_')+source.count('pub fn test_ms_limit_')
    trial = Path('trial.lsrk')
    trial.write_text(source+'\n'+'\n'.join(tests)+'\n'+extra)
    p = subprocess.run([laser,'test',trial,'--json'],capture_output=True,text=True)
    if p.returncode:
        with (cache/'outcomes').open('a') as f:
            try:
                fail = json.loads(p.stdout)['failed']
                print(os.environ['SCHEMA_FILE'],count,'failed',fail,file=f)
            except (ValueError,KeyError):
                print(os.environ['SCHEMA_FILE'],count,'error',(p.stderr+p.stdout)[:180].replace('\n',' '),file=f)
        sys.exit(1)
    r = json.loads(p.stdout)
    assert r['ok'] and r['passed']==count>0

jobs = {row[0] for row in cases}
if not baseline.exists():
    trial(before,jobs,limits)
    baseline.touch()
if body == before:
    sys.exit(0)
limit = 'test_ms_limit_'+Path(os.environ['SCHEMA_FILE']).stem
if 'pub fn '+limit+'(' in limits:
    trial(select(body+'\n'+limits,limit),set())
# Each fault edits one line. Find all roots that reach the enclosing declaration.
i = next((i for i,(a,b) in enumerate(zip(body,before)) if a!=b),min(len(body),len(before)))
names = re.findall(r'(?m)^(?:pub )?(?:fn|record|const|sum) (\w+)',before[:i])
if names:
    needle = re.compile(r'(?m)^(?:pub )?(?:fn|record|const|sum) '+names[-1]+r'\b')
    parts = {job:select(body,job) for job in sorted(jobs)}
    hits = sorted((len(s),job) for job,s in parts.items() if needle.search(s))
    if hits:
        first = hits[0][1]
        trial(parts[first],{first})
        jobs = {job for _,job in hits[1:]}
if jobs:
    trial(body,jobs)
