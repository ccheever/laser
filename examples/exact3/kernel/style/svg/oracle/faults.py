"""Cache only completed three-arm refusals with their exact replay inputs."""
from pathlib import Path
import hashlib, json, os, sys, csv
import run as group
import check as c

here=group.here
state=here/'faults.json'

def sha(b):
    return hashlib.sha256(b).hexdigest()

def fingerprint(body,fixture):
    paths=[here/f for f in ('run.py','fast.py','faults.py','mutations.tsv','replay.lsrk','vectors.txt','percent.lsrk','inputs.py','provider.py')]
    paths+=[group.root/'oracle'/f for f in ('focus.py','test_report.py','writers.py','check.py')]
    paths+=[group.root/'shapes/oracle/provider.py']
    paths+=sorted(p for p in (group.root/'vendor').rglob('*') if p.is_file())
    manifest={str(p.relative_to(group.root)):sha(p.read_bytes()) for p in paths}
    return dict(program=sha(body.encode()),tests=sha(fixture.encode()),
                dependencies=sha(json.dumps(manifest,sort_keys=True).encode()),
                compiler=os.environ['K_PIN'],binary=sha(Path(c.laser).read_bytes()))

def checked(body,fixture):
    key=fingerprint(body,fixture)
    names=[row[0] for row in csv.reader((here/'mutations.tsv').read_text().splitlines(),delimiter='\t')]
    assert names and len(set(names))==len(names)
    if state.exists():
        saved=json.loads(state.read_text())
        if saved['inputs']==key and saved['refused']==names and saved['arms']==c.arms and saved['tests']>0:
            print('Verified replay inputs for',len(names),'refusals',flush=True)
            return saved
    path=c.target/'svg-faults'
    path.mkdir(exist_ok=True,parents=True)
    stage=c.stage
    try:
        c.stage={}
        results=c.writers.mutation_pass(here,body,fixture,c.run,c.laser,c.arms,path)
        assert results['refused']==names
        results.update(inputs=key,fault_commands=c.stage['commands'])
        state.write_text(json.dumps(results,indent=2)+'\n')
        return results
    finally:
        c.stage=stage

if __name__=='__main__':
    print(len(checked(group.code(),group.tests())['refused']))
