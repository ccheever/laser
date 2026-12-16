"""Stage minimal consumers next to the same published interfaces as the group."""
from pathlib import Path
import os,sys,shutil,subprocess,json
here=Path(__file__).resolve().parent
native=here.parent
sys.path.insert(0,str(native/'oracle'))
from stage import stage
out=Path(os.environ['CARGO_TARGET_DIR'])/'cli-native/repro'
out.mkdir(exist_ok=True,parents=True)
stage(native,out)
for src in [native/'packages.lsrk',native/'slot.lsrk',native.parent/'shared/compile_call.lsrk']:
    shutil.copyfile(src,out/src.name)
tests=[]
for path in sorted(here.glob('*.lsrk')):
    dest='probe_'+path.name
    shutil.copyfile(path,out/dest)
    if path.stem!='native': tests.append(dest)
os.chdir(out)
laser=os.environ['LASER']
callback=subprocess.run([laser,'check','probe_native.lsrk'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
print(callback.stdout)
if callback.returncode and 'function parameters require a private function' not in callback.stdout:
    raise SystemExit(callback.returncode)
result=subprocess.run([laser,'test',*tests,'--json'],capture_output=True,text=True)
print(result.stderr,result.stdout)
report=json.loads(result.stdout)
assert not result.returncode and report['ok'] and len(report['entries'])==len(tests)
assert all(t['status']=='complete' for t in report['entries'])
