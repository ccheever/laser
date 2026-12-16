"""The growth policy has no imports. Sweep just the function and its boundaries."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

def verify(root, report):
    files=[root/'capacity.lsrk',root/'oracle/capacity_edges.lsrk',Path(__file__)]
    digest=hashlib.sha256(report['compiler'].encode())
    for path in files:
        digest.update(path.read_bytes())
    reasons=root/'mutation-survivors.tsv'
    digest.update(reasons.read_bytes())
    key=digest.hexdigest()
    stamp=root/'capacity-sweep.json'
    results=root/'capacity-mutations.tsv'
    if stamp.exists() and results.exists():
        old=json.loads(stamp.read_text())
        if old['inputs']==key and old['results']==hashlib.sha256(results.read_bytes()).hexdigest():
            return old
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as directory:
        w=Path(directory)
        for path in files[:2]:
            shutil.copy(path,w)
        test='cat capacity.lsrk capacity_edges.lsrk > growth.lsrk && "$LASER" test growth.lsrk --json'
        args=['kmutate','capacity.lsrk','--root','.', '--run',test,'--max','40',
              '--jobs','1','--out',str(results)]
        status=subprocess.run(args,cwd=w).returncode
        def rows(path):
            return list(csv.DictReader(path.read_text().splitlines(),delimiter='\t'))
        def identity(row):
            return tuple(row[k] for k in ('file','line','was','became'))
        faults=rows(results)
        survivors=[f for f in faults if f['result']=='SURVIVED']
        assert faults and all(f['result'] in ('refused','SURVIVED') for f in faults)
        assert status==int(bool(survivors))
        assert sorted(map(identity,survivors))==sorted(map(identity,rows(reasons)))
    record=dict(seeded=len(faults),refused=len(faults)-len(survivors),equivalent=len(survivors),inputs=key,compiler=report['compiler'],results=hashlib.sha256(results.read_bytes()).hexdigest(),
                command=' '.join(args[:-1]+[results.name]))
    stamp.write_text(json.dumps(record,indent=2)+'\n')
    return record

if __name__=='__main__':
    print(verify(Path(__file__).resolve().parents[1],dict(compiler=os.environ['K_PIN'])))
