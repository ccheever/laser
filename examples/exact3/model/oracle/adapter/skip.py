"""In a separate workspace skip each K binding, one operation per run."""
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

s=Path(os.environ['S'])
root=s/'skip'
shutil.copytree(s/'integrated',root,dirs_exist_ok=True)
env=dict(os.environ,CARGO_TARGET_DIR=str(s/'skip-target'))
env.pop('MODEL_SKIP',None)
env.pop('MODEL_PAD',None)
for key in ('MODEL_SKIP_AT','MODEL_RETURN_RUST','MODEL_ANSWER'):
    env.pop(key,None)
from pad import pad
pad(root)
entries=set()
def gate(match):
    declaration,name=match.groups()
    entries.add(name)
    key='"'+name+'"'
    if 'mode: u32' in declaration:
        key='&format!("'+name+'/{mode}")'
    return declaration+f'''
    let call: &str = {key};
    if crate::skip_at() {{
        eprintln!("skipped {{call}}");
        return Ok(Default::default());
    }}
    if let Ok(skip) = std::env::var("MODEL_SKIP") {{
        if call == skip {{
            eprintln!("skipped {{call}}");
            return Ok(Default::default());
        }}
    }} else {{
        eprintln!("used {{call}}");
    }}
'''
for name in ('model.rs','bridge.rs','faulty.rs'):
    f=root/'model-k'/name
    f.write_text(re.sub(r'^(pub fn (model_\w+)\(.*? -> Result<.*? \{)',gate,f.read_text(),flags=re.M))
with (root/'model-k/model.rs').open('a') as bindings:
    bindings.write("""
pub(crate) fn skip_at() -> bool {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static INDEX: AtomicUsize = AtomicUsize::new(1);
    let Ok(skip) = std::env::var("MODEL_SKIP_AT") else { return false; };
    INDEX.fetch_add(1, Ordering::Relaxed) == skip.parse::<usize>().unwrap()
}
""")
cargo=['cargo','build','--offline','--locked','--release','-p','exact-model','--message-format=json']
with (s/'skip-artifacts').open('w') as manifest:
    subprocess.run(cargo,cwd=root,env=env,stdout=manifest,check=True)
binary=s/'probe-skip'
subprocess.run([sys.executable,'oracle/link.py',s/'skip-artifacts','oracle/protocol.rs',
                binary,s/'model.o',s/'packed.o'],env=env,check=True)
subprocess.run([sys.executable,'oracle/link.py',s/'skip-artifacts','oracle/adapter/growth.rs',
                s/'padded',s/'model.o',s/'packed.o'],env=env,check=True)
large=subprocess.run([s/'padded'],env=dict(env,MODEL_PAD='1'),capture_output=True,check=True)
assert large.stdout==(s/'reference-growth.log').read_bytes()
sizes=re.findall(rb'^loan (\d+)$',large.stderr,re.M)
assert list(map(int,sizes))==[1<<23,1<<24],large.stderr[:200]
(s/'growth.log').write_bytes(b' '.join(sizes)+b'\n')
answer=(s/'reference-protocol.log').read_bytes()
control=subprocess.run([binary],capture_output=True,env=env,check=True)
assert control.stdout==answer
calls=sorted(set(re.findall(r'^used (model_\S+)',control.stderr.decode(),re.M)))
assert {k.split('/')[0] for k in calls}==entries-{'model_fault_session'}, (calls,entries)
# The control must actually reach every production operation, even if
# a replacement Rust implementation would produce identical bytes.
required={'model_delivered'}
for fn,modes in {
    'model_session': [0,1,2,3,4,8,9,11,14],
    'model_ledger': [0,1,2,3],
    'model_run': [1,2,3,4,5,6,10,29],
    'model_encode': [1,2,3,4,5,12,13,14,15,22,23,24,28],
}.items():
    required.update(f'{fn}/{mode}' for mode in modes)
assert required==set(calls),required.symmetric_difference(calls)
for call in calls:
    p=subprocess.run([binary],env=dict(env,MODEL_SKIP=call),capture_output=True,timeout=60)
    assert ('skipped '+call+'\n').encode() in p.stderr, call
    assert p.returncode in (0,101) and p.stdout!=answer,(call,p.returncode,p.stderr[:200])
    print('refused skip',call,flush=True)

# The cfg(test) entry is reached only by the integrated fault search.
env['CARGO_ENCODED_RUSTFLAGS']+='\x1f-Clink-arg='+str(s/'faults.o')
p=subprocess.run(['cargo','test','--offline','--locked','--release','-p','exact-model',
    'mutants_are_found_with_minimal_schedules','--','--nocapture'],
    cwd=root,env=dict(env,MODEL_SKIP='model_fault_session/2'),capture_output=True)
(s/'skip-fault.log').write_bytes(p.stdout+p.stderr)
assert p.returncode==101 and b'skipped model_fault_session/2' in p.stderr and b'1 failed' in p.stdout
print('refused skip model_fault_session/2')

from methods import check
check(root,s,env,cargo)
