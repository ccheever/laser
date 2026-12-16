"""One isolated replay against a preassembled vector set."""
from pathlib import Path
import os,sys,subprocess,re,json
files=Path('order').read_text().splitlines()
src='\n'.join(Path(f).read_text() for f in files)
src='\n'.join([s for s in src.splitlines() if s.startswith('from ')]+[s for s in src.splitlines() if not s.startswith('from ')])
Path('cases.lsrk').write_text(src+'\n')
names=re.findall(r'^pub fn (test_\w+)\(',src,re.M)
assert names
def run(*args):
    return subprocess.check_output(args,text=True)
if sys.argv[1]=='fast':
    exports=[arg for n in names for arg in ['--wasm-export','laser_'+n]]
    run(os.environ['LASER'],'build','cases.lsrk','--target=wasm32','--lean','--release',*exports,'-o','cases.wasm')
    assert int(run('node','wasm.js'))==len(names)
else:
    p=json.loads(run(os.environ['LASER'],'test','cases.lsrk','--pilot-fuel','200000000','--native-timeout-ms','30000','--json'))
    assert p['ok'] and p['passed']==len(names) and not p['fuel_exhausted']
    entry,=p['entries']
    assert entry['status']=='complete' and entry['path']=='cases.lsrk'
    assert sorted(t['name'] for t in entry['tests'] if t['status']=='passed')==sorted(names)
