"""Build the K production library and replay the checked-in vectors without Rust."""
import json, re, shlex, hashlib
from stage import *
import replay, vendor, verify

directory=work/'standalone'
directory.mkdir(exist_ok=True,parents=True)
laser=os.environ['LASER']
env=dict(os.environ)
for key in ('RUST_TREE','EXACT3_BASE','LANE_ROOT'):env.pop(key,None)
sdks=compatible_sdks()
if sdks: env['SDKROOT']=str(sdks[0])
runs=[]
def run(rung,args):
    print(shlex.join(args))
    result=subprocess.run(args,cwd=directory,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    print(result.stdout[-560:])
    result.check_returncode()
    entry=dict(command=shlex.join(args).replace(laser,'$LASER'),exit=result.returncode,rung=rung)
    lean=re.search(r'LEAN (\d+)/(\d+)',result.stdout)
    if lean:entry.update(approved=int(lean[1]),residual=int(lean[2])-int(lean[1]))
    passed=re.search(r'(\d+)/(\d+) passed \(Native',result.stdout)
    if passed:
        assert int(passed[1])==int(passed[2])==count
        entry.update(passed=count)
    runs.append(entry)
    return result.stdout
for p in Path('vendor/base').glob('*.lsrk'): shutil.copy(p,directory)
vendor.stage_syntax(directory)
source='\n'.join(Path(file).read_text() for file in Path('sources.txt').read_text().splitlines())
tests=replay.selected('quote ops small param split history row state request selection comments')+(here/'guards.lsrk').read_text()
count=tests.count('pub fn test_cli_')
(directory/'forma_edit.lsrk').write_text(source)
(directory/'replay.lsrk').write_text(source+'\n'+tests)
run(1,[laser,'build','forma_edit.lsrk','--lean','--release','--static-lib','libforma_edit.a'])
run(2,[laser,'test','replay.lsrk'])
verify.work=directory
assert verify.wasm(source,tests,run)==count
summary=dict(compiler_pin=os.environ['K_PIN'],exact3_pin=os.environ['EXACT3_PIN'],runs=runs,
             tests=count,wasm_cases=count,source_sha256=hashlib.sha256(source.encode()).hexdigest(),
             replay_sha256=hashlib.sha256(tests.encode()).hexdigest())
(here/'standalone.json').write_text(json.dumps(summary,indent=2)+'\n')
