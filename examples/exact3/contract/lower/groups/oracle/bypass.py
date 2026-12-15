"""Force an early default return in each generated binding, one at a time."""
from pathlib import Path
import json,os,re,shutil,subprocess,sys
here=Path(__file__).resolve().parent
work=Path(os.environ['CARGO_TARGET_DIR'])/'lower_groups'
rust=(here/'bypass.rs').read_text()
bindings=sorted(set(re.findall(r'\b(cl_\w+)\(',rust)))
abi=(work/'abi/groups.rs').read_text()
for name in bindings:
    call='    let st = unsafe { laser_'+name+'('
    assert abi.count(call)==1
    abi=abi.replace(call,'''    if std::env::args().nth(1).as_deref()==Some("'''+name+'''"){
        eprintln!("skipped '''+name+'''");
        return Ok(Default::default());
    }
'''+call)
(work/'instrumented.rs').write_text(abi)
shutil.copyfile(here/'bypass.rs',work/'bypass.rs')
subprocess.run(['rustc','--edition=2024','bypass.rs','-L.','-lstatic=groups','-o','bypass'],cwd=work,check=True)
subprocess.run(['./bypass'],cwd=work,check=True)
for name in bindings:
    p=subprocess.run(['./bypass',name],cwd=work,text=True,capture_output=True)
    assert p.returncode and 'skipped '+name in p.stderr and 'panicked' in p.stderr,name
print(len(bindings),'binding bypasses refused',flush=True)
if sys.argv[1:]==['record']:
    path=here.parent/'evidence.json'
    evidence=json.loads(path.read_text())
    evidence['bypass']={'command':'python3 -B oracle/bypass.py record','refused':bindings}
    path.write_text(json.dumps(evidence,indent=2)+'\n')
