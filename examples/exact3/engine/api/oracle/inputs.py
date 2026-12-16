"""Bind active sweep results to their full inputs. Keep historic runs separate."""
from pathlib import Path
from hashlib import sha256
from collections import Counter
import json
import os
import sys

def digest(name):
    return sha256(Path(name).read_bytes()).hexdigest()

def rows(path):
    return [l.split('\t') for l in Path(path).read_text().splitlines()[1:]]

def verify():
    paths=Path('order').read_text().splitlines()+['oracle/matrix.lsrk']
    pins=rows('mutation-pins.tsv')
    assert [f for f,_,_ in pins]==paths
    for f,pin,checksum in pins: assert digest(f)==checksum,f
    counts=rows('mutation-results.tsv')
    assert [row[0] for row in counts]==paths
    survivors=Counter(row[0] for row in rows('mutation-survivors.tsv'))
    for f,n,refused,timeout,remaining in counts:
        assert int(n)==int(refused)+int(remaining)<=40 and timeout=='0',f
        assert survivors[f]==int(remaining),f
    # The inventory includes every joined source, vendor, fixture, stock
    # vector, test, runner and script. No access to a checkout is needed.
    inputs=set(paths+['order','mutation-results.tsv','mutation-pins.tsv','mutation-survivors.tsv'])
    for pattern in ('**/*.lsrk','oracle/vectors/*','oracle/pilot.rs','oracle/pilot.sh','oracle/link.py',
                    'oracle/sweep.sh','oracle/fault-test.sh','oracle/faults.sh','oracle/results.py',
                    'oracle/join.py','oracle/pack.py','oracle/focus.py','oracle/group.py','oracle/mutate.py'):
        inputs.update(str(p) for p in Path('.').glob(pattern) if p.is_file() and 'shared' not in p.parts)
    manifest=Path('mutation-inputs.json')
    if sys.argv[1:]:
        assert sys.argv[1]=='--record' and sys.argv[2:]
        active=sorted(sys.argv[2:])
        compiler=os.environ['K_PIN']
    else:
        cached=json.loads(manifest.read_text())
        active=cached['swept']
        compiler=cached['compiler']
    assert set(active)<=set(paths)
    assert all(pin==compiler for f,pin,_ in pins if f in active)
    files={f:digest(f) for f in sorted(inputs)}
    key=sha256(json.dumps([compiler,files],sort_keys=True).encode()).hexdigest()
    record=dict(compiler=compiler,swept=active,sha256=key,files=files)
    if sys.argv[1:]:
        manifest.write_text(json.dumps(record,indent=2)+'\n')
    else:
        if cached!=record:
            raise ValueError(('mutation inputs changed',set(cached['files'].items())^set(files.items())))
        current=os.environ.get('K_PIN') or os.environ.get('LASER_PIN')
        if current and current!=compiler: raise ValueError('recorded sweep is for a different compiler')
        print('verified mutation inputs',key,len(active),'swept at',compiler,len(paths)-len(active),'historical')
if __name__=='__main__': verify()
