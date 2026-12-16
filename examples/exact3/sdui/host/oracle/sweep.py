"""Verify the exact inputs of the two audit sweeps. Older rows are history."""
from pathlib import Path
import csv,hashlib,json,os

def manifest():
    paths=[Path(p) for p in ['check.sh','order',*Path('order').read_text().split(),
        'oracle/check.py','oracle/results.py','oracle/artifacts.py','oracle/join.py',
        'oracle/sweep.py','oracle/mutations.tsv','oracle/mutation-audit3-runs.json',
        'oracle/wasm.mjs','oracle/mutation-audit3.tsv','mutation-survivors.tsv']]
    paths.extend(Path('vendor').rglob('*'))
    paths.extend(Path('oracle').glob('*.lsrk'))
    return dict(compiler=os.environ.get('K_PIN') or os.environ['LASER_PIN'],
                files={str(p): hashlib.sha256(p.read_bytes()).hexdigest()
                       for p in sorted(paths) if p.is_file() and '__pycache__' not in p.parts})

def verify():
    current=manifest()
    recorded=json.loads(Path('oracle/mutation-audit3-inputs.json').read_text())
    assert current==recorded,'Changed sweep inputs. Refresh the applicable sweeps and their manifest.'
    with open('oracle/mutation-audit3.tsv') as f:
        rows=list(csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE))
    original=json.loads(Path('oracle/mutation-audit3-runs.json').read_text())
    result={}
    for name in ('chart.lsrk','prj1.lsrk'):
        baseline=original[name]
        assert baseline['compiler']==current['compiler']
        # Only tests were added after the initial sweep. Check the original
        # implementation, scripts and vendored inputs against this checkout.
        changed=[p for p,h in baseline['files'].items() if current['files'][p]!=h]
        assert set(changed)<={'oracle/replay.lsrk','oracle/vectors.lsrk','oracle/edges.lsrk'},changed
        lines=Path(name).read_text().splitlines()
        cases=[r for r in rows if r['file']==name]
        assert len(cases)==40
        for r in cases:
            assert r['compiler']==current['compiler'] and r['source'].strip()==lines[int(r['line'])-1].strip()
            assert r['result']=='refused' or (r['result']=='SURVIVED' and r['follow_up'] in ('equivalent','refused'))
        result[name]=dict(faults=len(cases),initial=baseline['revision'],extended_tests=changed,
                          fast_refusals=baseline['fast_refusals'],
                          follow_up_refusals=sum(r['follow_up']=='refused' for r in cases),
                          equivalent=sum(r['follow_up']=='equivalent' for r in cases))
    return dict(matched_files=len(current['files']),compiler=current['compiler'],current=result,
                historical_only=sorted(set(r['file'] for r in rows)-set(result)))

if __name__=='__main__':
    print(json.dumps(manifest(),indent=2))
