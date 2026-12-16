"""Exercise the overlay against unchanged offline test bodies, including stale bindings."""
import toolchain
from group import *
import re
import runpy
from source import folder
from overlay import install

stage=OUT/'ledger_offline-src/corpus/src'
stage.mkdir(parents=True,exist_ok=True)
(stage/'main.rs').write_bytes((SRC/'main.rs').read_bytes())
install(stage,SRC)
# The binary crate is not a rustc library. Expose the private test functions
# to the scratch driver, keeping their assertions and inputs intact.
def expose(s):
    return re.sub(r'#\[test\]\s+fn (\w+)\(',r'pub fn \1(',s.replace('mod tests {','pub mod tests {').replace('mod tests;','pub mod tests;'))
calls=[]
mods={}
for name in ['ledger','reduce','representatives','shape']:
    original=(stage/(name+'.rs')).read_text()
    renamed=expose(original)
    mods[name+'.rs']=lambda _,s=renamed:s
    if name=='reduce':
        original=(SRC/'reduce_tests.rs').read_text()
        mods['reduce_tests.rs']=expose
    for f in re.findall(r'#\[test\]\s+fn (\w+)\(',original):
        if name=='ledger' and not f.startswith(('seeded_match_swap','seeded_ledger_refuses','strata_are')): continue
        calls.append(f'{name}::tests::{f}')
assert len(calls)==8,calls
main='''mod lc {include!(concat!(env!("LC_LIB"),"/ledger.rs"));}
mod lc_ledger;
'''+(folder/'dispatch.rs').read_text()+'''
fn main(){
    assert!(run(&["case".to_owned(),"bad".to_owned()]).unwrap_err().contains("development seed"));
    assert!(run(&[]).unwrap_err().starts_with("usage:"));
'''+''.join(c+'();\n' for c in calls)+'}'
exe=compile_oracle('ledger_offline',main,mods,['ledger'])
run(exe)
print('Offline tests passed',calls)
if 'record' in sys.argv:
    evidence=folder.parent/'evidence.json'
    report=json.loads(evidence.read_text())
    assert report['source_sha256']==hashlib.sha256((OUT/'ledger.lsrk').read_bytes()).hexdigest()
    report['commands'].extend(COMMANDS)
    report['offline']=calls
    evidence.write_text(json.dumps(report,indent=2)+'\n')
