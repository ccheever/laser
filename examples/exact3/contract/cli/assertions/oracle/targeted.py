"""Refuse explicit faults on the smallest replay containing the changed line."""
import hashlib, json
from pathlib import Path
from audit import fingerprint
from values_mutations import mutations,shared_mutations

def edits(root,modules):
    for name,before,after in mutations:
        match=[m for m in modules if '/' not in m and before in (root/m).read_text()]
        if name=='preview': match=['previews.lsrk']
        if name=='lower_select': match=['vendor/lower/asserts.lsrk']
        assert len(match)==1,(name,match)
        yield name,match[0],match[0],before,after
    for name,file,before,after in shared_mutations:
        yield name,'provenance_pass.lsrk',file,before,after

def targeted(root,work,run,report,modules):
    saved=root/'oracle/targeted.json'
    known=json.loads(saved.read_text()) if saved.exists() else {}
    pin=report['compiler_pin']
    inputs={}
    checked=set()
    results={}
    for name,module,file,before,after in edits(root,modules):
        path=work/file
        body=path.read_text()
        assert body.count(before)==1,(name,before)
        if module not in inputs:
            inputs[module]=fingerprint(work,module,pin)
        key=hashlib.sha256(json.dumps([inputs[module],file,before,after,
            Path(__file__).read_text()]).encode()).hexdigest()
        previous=known.get(name,{})
        if (previous.get('sha256')==key and previous.get('compiler_pin')==pin
            and previous.get('refused') and previous.get('exit')==1):
            report['rungs']['2'].append(dict(previous,retained=True))
            results[name]=previous
            continue
        args=['python3','audit_run.py',module,'--fast']
        if module not in checked:
            run(2,'baseline_'+Path(module).stem,args)
            assert report['rungs']['2'][-1]['exit']==0,module
            checked.add(module)
        try:
            path.write_text(body.replace(before,after))
            run(2,'mutant_'+name,args,mutant=True)
            entry=report['rungs']['2'][-1]
            if entry['exit']==0:
                report['failed_steps'].remove(entry['name'])
                entry['name']='fast_'+name
                entry.pop('refused')
                run(2,'mutant_'+name,args[:-1],mutant=True)
                entry=report['rungs']['2'][-1]
            entry.update(sha256=key,compiler_pin=pin)
            results[name]=entry
        finally:
            path.write_text(body)
    (work/'targeted.json').write_text(json.dumps(results,indent=2)+'\n')
