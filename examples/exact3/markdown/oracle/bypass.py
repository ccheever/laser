"""Return zero before each K call in a separate test build of the adapter."""
import os
import shutil
from pathlib import Path
import re
import subprocess

root=Path(os.environ["D"])
copy=root/"skipped"
(copy/"k").mkdir(exist_ok=True,parents=True)
for name in ['mw.rs','mx.rs']:
    shutil.copy(root/'k'/name,copy/'k'/name)
source=(root/"k/md.rs").read_text()
names={"request","video","range","caret","empty"}
for name in names:
    source,n=re.subn(rf"^pub fn md_{name}\(.*\) -> Result<.*> \{{",lambda m:m[0]+"\n    return Ok(0);",source,flags=re.M)
    if n!=1:raise ValueError(name)
(copy/"k/md.rs").write_text(source)
subprocess.run(["rustc","--edition","2021","-Awarnings","--crate-type","rlib","--crate-name","port",
                Path(os.environ['OVERLAY'])/"markdown/src/lib.rs","-L",f"native={root}/k","-o",copy/"libport.rlib"],
               env=dict(os.environ,D=str(copy)),check=True)
for path,expected in [(root,"ok"),(copy,"FAILED")]:
    subprocess.run(["rustc","--edition","2021","--test","oracle/bypass.rs",
                    "--extern","stock="+(root/"rlib").read_text(),
                    "--extern","port="+str(path/"libport.rlib"),"-L",f"native={root}/k","-o",path/"probe"],check=True)
    result=subprocess.run([path/"probe","--test-threads=1"],stdout=subprocess.PIPE,text=True)
    if (result.returncode==0)!=(path==root) or set(re.findall(rf"^test (\w+) \.\.\. {expected}$",result.stdout,re.M))!=names:
        raise SystemExit(result.stdout)
print("refused",len(names),"adapter bypasses against stock Rust")

# Probe the completed FFI call, below the forwarding bodies. Even an exact
# answer from an unported function fails its own assertion.
from collections import Counter
lib=(Path(os.environ['OVERLAY'])/'markdown/src/lib.rs').read_text()
checks=Path("oracle/visits.rs").read_text()
inventory=Counter(re.findall(r'pub fn (\w+)\(',lib))
tested=Counter(re.findall(r'visit!\(\d+,\s*(?:\{\s*)?(?:[\w.:]+[.:])?(\w+)\(',checks))
if tested!=inventory or not tested:
    raise ValueError((inventory-tested,tested-inventory))
binding=(root/"k/md.rs").read_text()
for name,tag in dict(request="op",video=0,range=40,caret=41,empty=42).items():
    pattern=rf"(^pub fn md_{name}\(.*?LaserError::from_status\(st\)\?;)"
    record=f'crate::VISITS.with(|v| v.borrow_mut().push({tag}));'
    binding,n=re.subn(pattern,lambda m:m[0]+'\n    '+record,binding,flags=re.S|re.M)
    if n!=1: raise ValueError(name)
lib+="""
thread_local! { static VISITS: std::cell::RefCell<Vec<u32>> = Default::default(); }
pub fn take_visits() -> Vec<u32> { VISITS.with(|v| v.take()) }
"""
stock=(Path(os.environ['R'])/'markdown/src/wire.rs').read_text()
seed=re.search(r'^pub fn json_string\(.*?^\}',stock,re.M|re.S)[0]
mutant,n=re.subn(r'^    pub fn json_string\(.*?^    \}',lambda m:seed,lib,flags=re.M|re.S)
if n!=1: raise ValueError('missing json_string')
for label,body in [('visits',lib),('returned-stock',mutant)]:
    test=root/label
    (test/'k').mkdir(parents=True,exist_ok=True)
    for name in ['mw.rs','mx.rs']:
        shutil.copy(root/'k'/name,test/'k'/name)
    (test/'k/md.rs').write_text(binding)
    (test/'lib.rs').write_text(body)
    subprocess.run(['rustc','--edition','2021','--crate-type','rlib','--crate-name','port',
                    test/'lib.rs','-o',test/'libport.rlib','-L',f'native={root}/k','-lstatic=md'],
                    env=dict(os.environ,D=str(test)),check=True)
    subprocess.run(['rustc','--edition','2021','oracle/visits.rs','--extern','stock='+(root/'rlib').read_text(),
                    '--extern','port='+str(test/'libport.rlib'),'-L',f'native={root}/k','-o',test/'probe'],check=True)
    probe=subprocess.run([test/'probe'],stderr=subprocess.PIPE,text=True)
    if label=='visits':
        if probe.returncode:raise SystemExit(probe.stderr)
        print('matched',sum(tested.values()),'public functions to completed K calls')
    elif not probe.returncode or 'missed' not in probe.stderr or 'wire::json_string' not in ''.join(probe.stderr.split()):
        raise SystemExit('wrong outcome for stock bypass '+probe.stderr)
print('refused stock wire::json_string after matching its output')
