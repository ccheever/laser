"""Drive the engine harness and check the exact inputs to each mutation run."""
import hashlib
import json
from pathlib import Path
import runpy
import sys
import subprocess

import section
from run import commands, here, run, scratch, compiler_pin, test

root = here/'prepare'
vectors = root/'oracle/vectors'
cache = root/'seeds.json'
mode = sys.argv[1] if sys.argv[1:] else 'full'
previous = json.loads(cache.read_text()) if cache.exists() else {}
recorded = {}


def group_run(*args, **kwargs):
    if args == ('node', here/'oracle/wasm.mjs'):
        return run('node', here/'prepare/oracle/wasm.mjs')
    return run(*args, **kwargs)


def cases(source, name, failure=False):
    if not failure:
        return test(source,name)
    # Each key includes the full joined mutant, recorded inputs and tests.
    digest = hashlib.sha256(source.encode())
    digest.update(compiler_pin().encode())
    for script in [Path(__file__), here/'oracle/test_report.py', here/'oracle/run.py']:
        digest.update(script.read_bytes())
    key = digest.hexdigest()
    old = previous.get(name,{})
    if old.get('sha256')==key and old.get('failed',0)>0:
        commands.append('verified saved laser test failure for '+name+' '+key)
        recorded[name]=old
        return old['failed']
    failed=test(source,name,True)
    recorded[name]=dict(sha256=key,failed=failed)
    (scratch/'seed-progress.json').write_text(json.dumps(recorded,indent=2)+'\n')
    return failed


def verify_vectors(plan):
    section.folder=root/'oracle'
    section.scratch=vectors
    _,_,digests=section.replay(plan)
    section.scratch=scratch
    for tag,expected in digests.items():
        assert hashlib.sha256((scratch/(tag+'.bin')).read_bytes()).hexdigest()==expected,tag


def record(plan):
    recording(plan)
    verify_vectors(plan)


section.run = group_run
section.test = cases
recording = section.record
section.record = record
if mode not in ('full','record','test','link'):
    raise SystemExit('usage: check.sh [bench|sweep|record|test|link]')
section.main('prepare',mode)
if mode=='full':
    path=root/'evidence.json'
    report=json.loads(path.read_text())
    path.write_text('{"ok":false,"reason":"mutation verification pending"}\n')
    cache.write_text(json.dumps(recorded,indent=2)+'\n')
    sweep=runpy.run_path(str(root/'oracle/sweep.py'))
    report['rungs']['2']['sweep']=dict(
        commands=['./check.sh sweep','python3 oracle/sweep.py'],
        sha256=sweep['proof'],tried=len(sweep['rows']),survivors=len(sweep['survivors']))
    subprocess.run([sys.executable,'oracle/tables.py'],check=True)
    report['session_tables']=json.loads((scratch/'tables-result.json').read_text())
    report['session_tables']['note']='K fixture sessions only. Rust retains typed table storage in the Cargo adapter.'
    path.write_text(json.dumps(report,indent=2)+'\n')
