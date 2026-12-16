"""Bind cached kmutate trials to the actual test and production inputs."""
import csv
import hashlib
import json
import os
from pathlib import Path
import sys

group=Path(__file__).resolve().parents[1]
oracle=group/'oracle'
pin=os.getenv('K_PIN') or os.environ['LASER_PIN']


def sha(data):
    return hashlib.sha256(data).hexdigest()


def verify(unit,owner):
    with (group/'mutation-survivors.tsv').open() as stream:
        documented={(r['file'],r['line'],r['was'],r['became']):r['reason']
                    for r in csv.DictReader(stream,delimiter='\t')}
    results={}
    joined=['file\tline\twas\tbecame\tresult\treason']
    for folder,work,filename in [(group,unit,'unit.lsrk'),(group/'native',owner,'operations.lsrk')]:
        body=(work/filename).read_bytes()
        tests=(work/'tests.lsrk').read_bytes()
        assert tests.startswith(body)
        for name in (folder/'sources.order').read_text().split():
            path=folder/name
            src=path.read_bytes()
            file=str(path.relative_to(group))
            summary=oracle/'sweeps'/path.with_suffix('.json').name
            meta=json.loads(summary.read_text())
            if name=='owner.lsrk':
                data={'input': (work/'rcsync.lsrk').read_bytes(),'owner':src,'owner.lsrk':src,
                      'native_sweep.py':(oracle/'native_sweep.py').read_bytes(),'owner.rs':(work/'owner.rs').read_bytes()}
                command='python3 oracle/native_sweep.py'
            else:
                assert meta['file']==file
                data={'unit.lsrk':body,'suite':tests[len(body):],'original':src,'mutant.lsrk':src,
                      'sweep.py':(oracle/'sweep.py').read_bytes(),
                      'wasm.js':(group.parent/'oracle/schedule/wasm.js').read_bytes()}
                command='python3 oracle/sweep.py '+file+(' "$unit"' if folder==group else ' "$owner"')
            expected={k:sha(v) for k,v in data.items()}
            assert meta['compiler']==pin and meta['hashes']==expected, f'Stale inputs for {file}. Repeat {command}'
            with summary.with_suffix('.tsv').open() as stream:
                trials=list(csv.DictReader(stream,delimiter='\t'))
            assert len(trials)==(37 if name=='clock.lsrk' else 40),file
            survived=0
            for trial in trials:
                key=file,trial['line'],trial['was'],trial['became']
                if folder==group:
                    reason='-' if trial['result']=='refused' else documented[key]
                    joined.append('\t'.join(['sync/'+file,*key[1:],trial['result'],reason]))
                if trial['result']=='refused':
                    continue
                assert trial['result']=='SURVIVED',trial
                assert documented.get(key),key
                survived+=1
            assert meta['exit']==int(survived!=0)
            results[file]={'refused':len(trials)-survived,'equivalent':survived,'command':command,
                           'log_sha256':sha(summary.with_suffix('.tsv').read_bytes())}
    summary=oracle/'kmutate.tsv'
    projected='\n'.join(joined)+'\n'
    if '--project' in sys.argv:
        summary.write_text(projected)
    assert summary.read_text()==projected,'Update the combined portable ledger with --project'
    return results


if __name__=='__main__':
    results=verify(*map(Path,sys.argv[1:3]))
    print('Mutation sweeps',len(results),'files,',sum(x['refused'] for x in results.values()),
          'refused,',sum(x['equivalent'] for x in results.values()),'equivalent')
    if '--project' in sys.argv:
        sys.exit(0)
    path=group/'evidence.json'
    evidence=json.loads(path.read_text())
    evidence['rungs']['2']['sweeps']=results
    path.write_text(json.dumps(evidence,indent=2)+'\n')
