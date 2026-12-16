"""Name what each recorded mutation sweep ran on, and say whether it still holds.

A sweep result holds while the swept K file, every K file the fault stage
joins, its tests and vectors, the scripts that run them and the compiler pin
are unchanged. `record` writes those hashes beside the TSV files; the full
check calls `verify` and records, per sweep, whether each input is unchanged.
"""
import hashlib, json, os, sys
from pathlib import Path

def inputs():
    names=[n for listing in ('order','services') for n in Path(listing).read_text().splitlines()]
    names+=['../types.lsrk','../shared/process_output.lsrk','vendor/base/digest.lsrk','oracle/fixture.lsrk','oracle/vectors.json',
            'oracle/check.py','check.sh']
    names+=sorted(str(p) for p in Path('oracle').glob('*_tests.lsrk'))
    return {n:hashlib.sha256(Path(n).read_bytes()).hexdigest() for n in sorted(set(names))}

def record(directory,files):
    manifest=dict(k_pin=os.environ['K_PIN'],swept=sorted(files),inputs=inputs())
    (Path(directory)/'manifest.json').write_text(json.dumps(manifest,indent=1)+'\n')

def verify():
    report=[]
    for path in sorted(Path('oracle').glob('update*/manifest.json')):
        m=json.loads(path.read_text())
        now=inputs()
        changed=sorted(n for n in set(now)|set(m['inputs']) if now.get(n)!=m['inputs'].get(n))
        entry=dict(sweep=str(path.parent),k_pin=m['k_pin'],swept=m['swept'],
                   pin_current=m['k_pin']==os.environ.get('K_PIN'),changed_inputs=changed,
                   current=not changed and m['k_pin']==os.environ.get('K_PIN'))
        # Survivors rechecked against later tests: the recheck names its own inputs.
        recheck=path.parent/'recheck.json'
        if recheck.is_file():
            r=json.loads(recheck.read_text())
            if 'inputs' in r:
                moved=sorted(n for n in set(now)|set(r['inputs']) if now.get(n)!=r['inputs'].get(n))
                entry['survivors_rechecked']=len(r['survivors'])
                entry['recheck_changed_inputs']=moved
                entry['recheck_current']=not moved and r['k_pin']==os.environ.get('K_PIN')
                # Only tests, vectors and scripts may differ from the swept text.
                entry['swept_k_unchanged']=not any(n in m['swept'] or n.endswith(tuple(m['swept'])) for n in changed)
        report.append(entry)
    return report

if __name__=='__main__':
    if sys.argv[1]=='record': record(sys.argv[2],sys.argv[3:])
    else: print(json.dumps(verify(),indent=1))
