"""Verify the dependency closure of the recorded controller fault batches.

The original digest included unrelated catalog declarations. Keep it on
each result, and additionally check the transitive K inputs actually read
by the controller and its tests when combining more groups.
"""
import hashlib
import json
from pathlib import Path
import re


def inputs(work, body, compiler, name, tests):
    oracle=Path('release/oracle')
    source=oracle.parent/(name+'.lsrk')
    key=hashlib.sha256(compiler.encode())
    files=[source, oracle/('faults_'+name+'.py'), oracle/'fault_cache.py',
           Path('oracle/run.py'), Path('fix/oracle/batch.py'), Path('oracle/replay.py')]
    files.extend(sorted(Path('release/vendor').rglob('*.lsrk')))
    files.extend(sorted(Path('vendor/base').glob('*.lsrk')))
    declarations={}
    for m in re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|sum|record|owner) (\w+)[^\n]*(?:\n[ \t][^\n]*)*',body,re.M):
        assert m[1] not in declarations,m[1]
        declarations[m[1]]=m[0]
    imports={n:module for module,names in re.findall(r'^from "([^"]+)" import (.+)',body,re.M)
             for n in names.split(', ')}
    words=set(re.findall(r'\w+',source.read_text()+'\n'+tests))
    selected={}
    while words:
        word=words.pop()
        if word in selected:
            continue
        if word in declarations:
            selected[word]=declarations[word]
            words.update(re.findall(r'\w+',selected[word]))
        elif word in imports:
            dep=work/imports[word]
            files.append(dep)
            selected[word]=dep.name
    key.update(tests.encode())
    key.update(json.dumps(selected,sort_keys=True).encode())
    pending=set(files)
    seen=set()
    while pending:
        path=pending.pop()
        if path in seen:
            continue
        seen.add(path)
        if path.parent==work:
            for sibling in re.findall(r'^from "([^"]+)" import ',path.read_text(),re.M):
                pending.add(work/sibling)
    for path in sorted(seen,key=lambda p:(p.name,p.read_bytes())):
        key.update(path.name.encode()+b'\0'+path.read_bytes())
    return key.hexdigest()


def check(run,body,groups):
    import fault_cache
    oracle=Path('release/oracle')
    record=json.loads((oracle/'controller-inputs.json').read_text())
    labels=[]
    for name,tests in groups.items():
        result=json.loads((oracle/('refused_'+name+'.json')).read_text())
        current=inputs(run.work,body,run.report['compiler'],name,tests)
        entry=record[name]
        if entry['closure']!=current or entry['batch']!=result['sha256']:
            labels.extend(fault_cache.check(run,body,{name:tests}))
            continue
        assert entry['result']==hashlib.sha256(json.dumps(result,sort_keys=True).encode()).hexdigest()
        run.report.setdefault('sweeps',{})[name]=dict(result,closure=current)
        labels.extend(result['refused'])
        print(name,'cached refusals',len(result['refused']),flush=True)
    return labels
