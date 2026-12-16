"""Isolate the public Plan projection and exercise the actual imported functions."""
import csv
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from shared_join import imported
from receipts import digest

oracle = Path(__file__).resolve().parent
plan = oracle.parents[1]
entry = oracle/'adapter/plan_ops.lsrk'
guards = oracle/'guard_plan_ops.lsrk'

def test_source(work):
    files=['types','vendor/base/text','entry','reader','writer','generated/typed','semantics/oracle/layouts']
    body='\n'.join((plan/(f+'.lsrk')).read_text() for f in files)
    body+='\n'+(plan/'texts/common.lsrk').read_text().split('fn plan_texts_put')[0]
    body+='\n'+(oracle/'adapter/components.lsrk').read_text().split('@export_abi')[0]
    return imported(plan,work,body)+'\n'+guards.read_text()

def stage(work):
    work.mkdir(exist_ok=True)
    code=test_source(work)
    raw=entry.read_text()
    body=re.sub(r'(?m)^from .*\n','',raw)
    assert code.count(body)==1
    header,tail=code.split(body)
    tests=re.findall(r'(?m)^pub fn (test_plan_shared_\w+)\(',tail)
    assert tests
    tail+='\npub fn plan_projection_check() -> u32:\n'
    tail+=''.join(f'\tif not {name}(): return {i+1}\n' for i,name in enumerate(tests))+'\treturn 0\n'
    (work/'prefix').write_text(header)
    (work/'suffix').write_text(tail)
    shutil.copy(entry,work)
    shutil.copy(oracle/'plan_driver.py',work)

def sweep(work):
    stage(work)
    path=work.parent/'plan_ops.tsv'
    cmd=[os.environ.get('KMUTATE','kmutate'),entry.name,'--root','.','--jobs','2','--max','40',
         '--seed','1','--timeout','300','--out',str(path),'--fast','python3 plan_driver.py',
         '--run','python3 plan_driver.py && "$LASER" test check.lsrk --json']
    proc=subprocess.run(cmd,cwd=work)
    assert proc.returncode in (0,1) and path.exists()
    return path

def dependencies(directory):
    # The staged prefix includes the exact vendored text, layouts, read
    # helpers and import declarations. The suffix includes the test driver.
    return {name:digest(directory/name) for name in
        ('prefix','suffix','plan_driver.py','plan.lsrk','tables.lsrk','rows.lsrk','records.lsrk')}

def verify_sweep(work,pin):
    saved=oracle/'mutations/plan_ops.tsv'
    record=json.loads((oracle/'mutations/plan_ops.json').read_text())
    inputs={p.name:digest(p) for p in (entry,guards)}
    staged=work/'plan_inputs'
    stage(staged)
    providers=record.pop('dependencies')
    if (pin!=record['compiler_pin'] or inputs!=record['inputs'] or
        dependencies(staged)!=providers or digest(saved)!=record['sha256']):
        saved=sweep(work/'sweep')
        record=dict(compiler_pin=pin,inputs=inputs,sha256=digest(saved))
    with saved.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    lines=entry.read_text().splitlines()
    for r in rows:
        assert r['file']==entry.name and r['source']==lines[int(r['line'])-1].strip()
        assert r['result'] in ('refused','SURVIVED')
    survivors=[(r['source'],r['was'],r['became']) for r in rows if r['result']=='SURVIVED']
    assert sorted(survivors)==sorted([
        ('if i>=as_u64(t.rows): return PLAN_NONE','>=','>'),
        ('if s.lent: return PLAN_NONE','s.lent','false')]),survivors
    return dict(**record,sampled=len(rows),refused=len(rows)-len(survivors),equivalent=len(survivors))

def bypass(work,laser):
    stage(work)
    source=work/'plan.lsrk'
    original=source.read_text()
    script=(work/'prefix').read_text()+re.sub(r'(?m)^from .*\n','',entry.read_text())+(work/'suffix').read_text()
    (work/'check.lsrk').write_text(script)
    def run():
        return int(subprocess.check_output([laser,'run','check.lsrk','--entry','plan_projection_check'],cwd=work,text=True))
    assert run()==0
    failures={}
    try:
        for fn in re.search(r'from "plan.lsrk" import (.*)',entry.read_text())[1].split(', '):
            header=re.search(r'(?m)^pub fn '+fn+r'\(.*\n\tfacets .*$',original)[0]
            answer={'plan_pool':['PlanStrings(id: 0, epoch: 0, pooled: 0, count: 0)'],
                    'plan_str':['PlanText(offset: 0, len: 0, lent: true)'],
                    'plan_view_by_tag':['0','4294967295']}.get(fn,['true','false'])
            for value in answer:
                source.write_text(original.replace(header,header+'\n\tif true: return '+value,1))
                case=run()
                assert case>0,(fn,value)
                failures[fn+' = '+value]=case
    finally:
        source.write_text(original)
    return failures

if __name__=='__main__':
    work=Path(sys.argv[1]).resolve()
    print(sweep(work))
