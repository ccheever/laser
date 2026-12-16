"""Named differential faults. Never accept a build failure as a killed seed."""
import json,os,tempfile
from pathlib import Path
import check as c
import sweep
from faults import faults

def inputs():
    paths=('cases.in','replay.py','faults.py','mutate.py','audit.json')
    return {k:sweep.digest(Path('oracle')/k) for k in paths}

def record(names):
    assert names==list(faults)
    Path('oracle/named.json').write_text(json.dumps(dict(inputs=inputs(),refused=names),indent=2)+'\n')

def verify():
    data=json.loads(Path('oracle/named.json').read_text())
    assert data['inputs']==inputs() and data['refused']==list(faults)
    return data['refused']

def main():
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as temp:
        c.work=Path(temp)
        source=c.stage()
        print(c.exercise(source),flush=True)
        refused=[]
        for name,(before,after) in faults.items():
            assert before in source,name
            c.exercise(source.replace(before,after,1),True)
            refused.append(name)
            print(name,'refused',flush=True)
        record(refused)
if __name__=='__main__': main()
