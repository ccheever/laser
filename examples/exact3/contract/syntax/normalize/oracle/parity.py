"""Run independent batches with bounded jobs and validate each named test."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json,os,subprocess,re

def checked(path,report,entry=None):
    r=json.loads(report.read_text())
    assert r['ok'] and not r['failed'] and r['fuel_exhausted']==0
    assert len(r['entries'])==1 and r['entries'][0]['status']=='complete'
    assert not r['entry_errors'] and set(r['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    assert Path(r['entries'][0]['path']).name==(entry or "replay_"+path.name)
    names=re.findall(rb'^pub fn (test_cs_norm_\w+)\(',path.read_bytes(),re.M)
    tests=r['entries'][0]['tests']
    assert len(names)==len(tests)==r['passed'] and len(names)>0
    assert sorted(n.decode() for n in names)==sorted(t['name'] for t in tests if t['status']=='passed')
    return r['passed']

def run(path):
    case=path.with_name("replay_"+path.name)
    report=path.with_suffix(".json")
    case.write_bytes(Path("norm.lsrk").read_bytes()+path.read_bytes())
    subprocess.run([os.environ['LASER'],'test',case,'--pilot-fuel','500000000',
                    '--native-timeout-ms','3600000','--json'],stdout=report.open('w'),check=True)
    total=checked(path,report)
    print(path,total,'passed',flush=True)
    return total

def inputs():
    return [*sorted(Path('.').glob('cases[0-9]*.lsrk')),Path('extras.lsrk'),Path('limits.lsrk')]

if __name__=='__main__':
    with ThreadPoolExecutor(max_workers=2) as pool:
        results=list(pool.map(run,inputs()))
    assert sum(results)==len(Path('hashes.txt').read_text().splitlines())+1
