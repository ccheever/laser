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
key = hashlib.sha256(os.environ['K_PIN'].encode()+before.encode()+vectors+Path('oracle/selection.py').read_bytes()+Path('oracle/fault.py').read_bytes()+Path(laser).read_bytes()+Path('oracle/replay.py').read_bytes()+limits.encode()).hexdigest()
baseline = cache/key
file = Path(os.environ['SCHEMA_FILE'])
original = (orig/file).read_text().splitlines()
edited = file.read_text().splitlines()
assert len(original)==len(edited)
changes = [i for i,(a,b) in enumerate(zip(original,edited),1) if a!=b]
assert len(changes)==int(body!=before)
line = changes[0] if changes else 0


def trial(source, jobs, extra=''):
    tests = [replay(i,row) for i,row in enumerate(cases) if row[0] in jobs]
    count = len(tests)+extra.count('pub fn test_ms_limit_')+source.count('pub fn test_ms_limit_')
    trial = Path('trial.lsrk')
    trial.write_text(source+'\n'+'\n'.join(tests)+'\n'+extra)
    # A compiler failure or an invalidated test entry is not a kill.
    # Save the first incomplete report and retry the same source once.
    for attempt in range(2):
        p = subprocess.run([laser,'test',trial,'--native-timeout-ms','3600000','--json'],capture_output=True,text=True)
        try:
            report = json.loads(p.stdout)
        except ValueError:
            report = {}
        complete = (report.get('entry_errors')==0 and report.get('fuel_exhausted')==0
                    and report.get('passed',0)+report.get('failed',0)==count>0
                    and set(report.get('arms',[]))=={'native-o3','native-asan-ubsan','pilot'})
        if complete and p.returncode==0 and report['ok'] and report['passed']==count:
            return
        if complete and p.returncode==1 and report['failed']>0:
            with (cache/'outcomes').open('a') as f:
                print(file,line,'failed',report['failed'],count,edited[line-1].encode().hex(),'three-arm',file=f)
            sys.exit(1)
        entries=report.get('entries',[])
        if (line and len(entries)==1 and entries[0]['status']=='rejected'
                and "expected exclusive upper bound '..<'" in entries[0]['error']
                and '..<' in original[line-1]
                and edited[line-1]==original[line-1].replace('..<','..<=',1)):
            with (cache/'outcomes').open('a') as f:
                print(file,line,'invalid-range',0,0,edited[line-1].encode().hex(),'rejected',file=f)
            sys.exit(1)
        name=hashlib.sha256(trial.read_bytes()).hexdigest()
        (cache/f'incomplete-{name}-{attempt}.log').write_text(p.stderr+p.stdout)
    with (cache/'outcomes').open('a') as f:
        print(file,line,'incomplete',name,file=f)
    sys.exit(1)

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
