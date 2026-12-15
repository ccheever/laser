"""Skip one generated Rust binding at a time in a disposable Cargo build."""
import json
import os
from pathlib import Path
import re
import subprocess

here=Path(__file__).resolve().parent
s=Path(os.environ['S'])
game=s/'overlay/game'
lib=game/'collide/rigid/src/lib.rs'
source=lib.read_text()
entries=sorted(set(re.findall(r'\bk::(\w+)\(',source)))
assert entries
bindings=(s/'abi/rigid.rs').read_text()
for entry in entries:
    # Report success without invoking K or writing any output parameter.
    pattern=r'(^pub fn '+entry+r'\(.*?\) -> Result<.*?> \{)'
    code='''
    if bypass("NAME") { return Ok(Default::default()); }'''.replace('NAME',entry)
    bindings,n=re.subn(pattern,lambda m:m.group(0)+code,bindings,flags=re.M)
    assert n==1,entry
bindings+='''
fn bypass(name: &str) -> bool {
    static SELECTED: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    if SELECTED.get_or_init(|| std::env::var("RIGID_SKIP").unwrap_or_default()) != name {
        return false;
    }
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(||eprintln!("bypassed {name}"));
    true
}
'''
# The wrappers are in the ffi module.
bindings=bindings.replace('if bypass("','if crate::bypass("')
pos=bindings.rindex('fn bypass(')
(s/'abi/skip.rs').write_text(bindings[:pos])
changed=source.replace('/abi/rigid.rs','/abi/skip.rs')
assert changed!=source
try:
    lib.write_text(changed+'\n'+bindings[pos:])
    args=['cargo','test','--offline','--locked','--no-run','--message-format=json',
          '--target-dir',str(s/'target'),'-p','exact-game-rigid-source']
    built=subprocess.run(args,cwd=game,capture_output=True,text=True)
    bins={}
    for line in built.stdout.splitlines():
        item=json.loads(line)
        if item['reason']=='compiler-message' and item['message']['level']=='error':
            print(item['message']['rendered'])
        if item['reason']=='compiler-artifact' and item.get('executable') and item['profile']['test']:
            bins[item['target']['name']]=item['executable']
    assert built.returncode==0 and bins,built.stderr
finally:
    lib.write_text(source)


def test(binary,skip):
    return subprocess.run([binary,'--test-threads=1','--nocapture'],cwd=game/'collide/rigid',
        env=dict(os.environ,RIGID_SKIP=skip),text=True,stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,timeout=120)


for binary in bins.values():
    baseline=test(binary,'')
    assert baseline.returncode==0,baseline.stdout[-1000:]
caught={}
for entry in entries:
    for suite,binary in bins.items():
        result=test(binary,entry)
        if result.returncode:
            assert 'bypassed '+entry in result.stdout,(entry,result.stdout[-600:])
            failed=re.search(r'test result: FAILED\. (\d+) passed; (\d+) failed',result.stdout)
            assert failed and int(failed[2]),(entry,result.stdout[-600:])
            caught[entry]=[suite,int(failed[2])]
            break
    if entry not in caught:print('SURVIVED',entry,flush=True)
(s/'skip.json').write_text(json.dumps(caught,indent=2)+'\n')
assert set(caught)==set(entries),sorted(set(entries)-caught.keys())
print('Bypass probes caught',len(caught))
