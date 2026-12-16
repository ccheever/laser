"""Test four seeded variants of every fragment, and bind the result to its full graph."""
import csv, os, hashlib, subprocess, json, tempfile
from pathlib import Path

files=Path('order').read_text().split()
report=Path('oracle/mutations.json')
command=['kmutate','SOURCE','--root','.', '--max','4','--jobs','2','--seed','147',
         '--run','bash check.sh fault','--out','RESULT.tsv']

def fingerprint():
    sources=[Path(p) for p in files]
    sources+=list(sorted(Path('vendor/base').glob('*.lsrk')))
    sources += [Path(p) for p in ['order','../process/policy.lsrk','oracle/replay.lsrk','oracle/vectors.json',
                                  'oracle/traces.py','oracle/fault.py','oracle/probe.cjs','oracle/vectors.py','check.sh']]
    return {str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in sources} | {
        'compiler':subprocess.check_output([os.environ['LASER'],'--version'],text=True).strip()}

def audit():
    before=fingerprint()
    if report.exists():
        data=json.loads(report.read_text())
        if data['inputs']==before and data['command']==command and set(data['results'])==set(files):
            return data['results']
    results={}
    env=dict(os.environ,LO_STORAGE_POLICY=str(Path('../process/policy.lsrk').resolve()))
    with tempfile.TemporaryDirectory() as temp:
        for source in reversed(files):
            path=Path(temp)/(source+'.tsv')
            cmd=command.copy()
            cmd[1]=source
            cmd[-1]=str(path)
            print(' '.join(cmd),flush=True)
            p=subprocess.run(cmd,env=env,text=True,capture_output=True)
            print(p.returncode,p.stdout[-1000:],p.stderr[-500:],flush=True)
            assert p.returncode in (0,1) and path.exists()
            rows=list(csv.DictReader(path.open(),delimiter='\t'))
            assert len(rows)==4 and all(r['result'] in ('refused','SURVIVED') for r in rows)
            results[source]=rows
    assert before==fingerprint()
    report.write_text(json.dumps(dict(command=command,inputs=before,results=results),indent=2)+'\n')
    return results

def verify():
    results=audit()
    faults=[r for p in files for r in results[p]]
    assert len(faults)==len(files)*4
    survivors=[f for f in faults if f['result']!='refused']
    import boundaries
    detected=boundaries.verify(survivors,report) if survivors else []
    return dict(first_pass=len(faults)-len(survivors),boundary_tests=detected,command=' '.join(command),fragments=len(files),refused=len(faults))

if __name__=='__main__':
    print(verify())
