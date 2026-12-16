"""Drive the engine harness and check the exact inputs to each mutation run."""
import hashlib
import json
from pathlib import Path
import runpy
import sys
import subprocess

import section
from run import commands, here, run, scratch, compiler_pin, test, laser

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
    # The reader has an independent suite and is absent from the
    # original fault fixtures. Keep their exact ordered module set.
    from groups import fragment
    reader=fragment(root/'readers.lsrk')+'\n'
    assert source.count(reader)==1
    source=source.replace(reader,'')
    # Each key includes the full joined mutant, recorded inputs and tests.
    digest = hashlib.sha256(source.encode())
    digest.update(compiler_pin().encode())
    for script in [Path(__file__), root/'oracle/wasm.mjs', here/'oracle/test_report.py', here/'oracle/run.py']:
        digest.update(script.read_bytes())
    key = digest.hexdigest()
    old = previous.get(name,{})
    if old.get('sha256')==key and old.get('failed',0)>0:
        commands.append('verified saved mutation rejection for '+name+' '+key)
        recorded[name]=old
        return old['failed']
    # The unchanged replay has already passed on Wasm. Only continue to
    # the slower three-arm run if the mutant survives that same stage.
    (scratch/'seed.lsrk').write_text(source)
    run(laser,'build','seed.lsrk','--target=wasm32','--lean','--release','-o','replay.wasm')
    result=run('node',root/'oracle/wasm.mjs',probe=True)
    if result.returncode:
        assert 'AssertionError' in result.stdout and 'laser_test_te_' in result.stdout,result.stdout
        failed=result.stdout.count('AssertionError [ERR_ASSERTION]')
        assert failed>0
    else:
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
        commands=['./check.sh sweep (original sample at 15b28bdc85)','python3 oracle/sweep.py'],
        sha256=sweep['proof'],tried=len(sweep['rows']),survivors=len(sweep['survivors']))
    subprocess.run([sys.executable,'oracle/tables.py'],check=True)
    report['session_tables']=json.loads((scratch/'tables-result.json').read_text())
    report['session_tables']['note']='K fixture sessions only. Rust retains typed table storage in the Cargo adapter.'
    for name in runpy.run_path(str(root/'oracle/stage.py'))['batches']:
        subprocess.run([sys.executable,'oracle/batch.py',name],check=True)
        report.setdefault('batches',{})[name]=json.loads((scratch/(name+'-result.json')).read_text())
    path.write_text(json.dumps(report,indent=2)+'\n')
