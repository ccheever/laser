"""Check sweep inputs and outcomes, without running a compiler per edit."""
import hashlib
import json
import os
from pathlib import Path

from mutate import changed,command,dependencies,folder,limit,rows,sha


def checked_edit(row):
    src=Path(row['file']).read_text().splitlines(keepends=True)
    i=int(row['line'])-1
    assert src[i].strip()==row['source'] and src[i].count(row['was'])==1,row
    src[i]=src[i].replace(row['was'],row['became'])
    return hashlib.sha256(''.join(src).encode()).hexdigest()


def verify():
    pin=os.environ['K_PIN']
    deps=dependencies()
    accepted={r['sha256'] for r in rows('mutation-survivors.tsv') if r['reason'].strip()}
    current={}
    for name in changed:
        cmd=command(name)
        path=Path(cmd[-1])
        receipt=path.with_suffix('.json')
        stamp=json.loads(receipt.read_text())
        assert len(stamp.pop('seeder_sha256'))==64
        assert stamp==dict(compiler_pin=pin,inputs=deps,command=cmd,report=sha(path)), \
            f'Stale mutation inputs for {name}. Check dependencies before refreshing.'
        entries=rows(path)
        assert len(entries)==limit and all(r['file']==name+'.lsrk' for r in entries)
        refused=equivalent=0
        stalled=[]
        for row in entries:
            if row['result']=='refused':
                refused+=1
            elif row['result']=='SURVIVED':
                assert checked_edit(row) in accepted,row
                equivalent+=1
            else:
                # This single timeout is reported separately, never credited
                # as a test refusal. At lo=n the empty merge sets lo=n again.
                assert (name,row['result'],row['line'],row['source'],row['was'],row['became'])==(
                    'inputs','timeout','177','while lo<n:','<','<='),row
                stalled.append(checked_edit(row))
        current[name]=dict(refused=refused,equivalent=equivalent,timeout=stalled,
                           receipt=str(receipt),receipt_sha256=sha(receipt))
    archive=folder/'archive.json'
    record=json.loads(archive.read_text())
    assert record['compiler_pin']==pin
    for file,digest in record['artifacts'].items():
        assert sha(file)==digest,file
    history=json.loads(Path('mutation-sweep.json').read_text())
    assert history['compiler_pin']==pin
    for file,entry in history['files'].items():
        if Path(file).stem not in changed:
            assert sha(file)==entry['sha256'],file
    shared=json.loads((folder/'shared.json').read_text())
    assert shared['compiler_pin']==pin
    for file,entry in shared['files'].items():
        assert sha(file)==entry['sha256'],file
    import progress
    witness=dict(arms=progress.exercise(),file='oracle/progress.py',sha256=sha('oracle/progress.py'),
                 rows=[32,33],observations=['changed allocation threshold','empty terminal merge'])
    return dict(progress=witness,current=current,archive=str(archive),archive_sha256=sha(archive),
                historical_edits=len(rows('mutation-sweep.tsv')),
                verifier_sha256=sha(__file__),driver_sha256=sha('oracle/mutate.py'),
                reasons_sha256=sha('mutation-survivors.tsv'))


if __name__=='__main__':
    print(json.dumps(verify(),indent=2))
