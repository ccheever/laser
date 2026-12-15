"""Link the state adapter with the lead's real K FIFO and exercise the worker."""
from pathlib import Path
import json, os, re, shutil, subprocess, sys
from adapter.patch import install

base=Path(os.environ['TMPDIR'])
rust=Path(os.environ['RUST_TREE']).resolve()
dest=base/'ring-worker'
dest.mkdir(exist_ok=True)
for source,alias in [('libcombined.a','libstate_k.a'),('combined.rs','state_k.rs')]:
    shutil.copyfile(base/source,dest/alias)
root=install(rust,dest)
package=root/'engine/core-engine'
src=package/'src'
for name in ['state.rs','clock_arm.rs']:
    shutil.copyfile(rust/'engine/core-engine/src'/name,src/name)
# The lead installs product before state. Leave product on Rust here
# while presenting the same import and dependency slots to state().
lib=src/'lib.rs'
original='use viewport::{after, layout_refusal, release_room, sample};'
assert lib.read_text().count(original)==1
lib.write_text(lib.read_text().replace(original,
    'use viewport::{after, layout_refusal, release_room};\nuse viewport::sample;'))
manifest=package/'Cargo.toml'
manifest.write_bytes((rust/'engine/core-engine/Cargo.toml').read_bytes())
# Apply the lead's exact carrier and grant transforms to fresh copies.
subprocess.run([sys.executable,'-B','-c',
    'import sys;sys.path.insert(0,"oracle");from adapter.groups import state;'
    'from pathlib import Path;state(Path(sys.argv[1]))',str(src)],cwd='..',check=True)
manifest.write_text(manifest.read_text().replace('[dependencies]',
    '[dependencies]\nce-bindings={package="state-k",path="state-k"}',1))
code=lib.read_text()
for needle,replacement in [('use alloc::collections::VecDeque;',Path('../oracle/adapter/queue.rs').read_text()),
        ('queue: VecDeque<QueuedInput>', 'queue: InputQueue'), ('queue: VecDeque::new()', 'queue: InputQueue::new()')]:
    assert code.count(needle)==1,needle
    code=code.replace(needle,replacement)
lib.write_text(code)
os.environ['CE_STATE_ABI']=str(dest)
cmd='cargo test --offline --locked -p exact-engine-worker'
log=dest/'worker.log'
with log.open('w') as output:
    result=subprocess.run(cmd.split(),cwd=root,stdout=output,stderr=subprocess.STDOUT)
text=log.read_text()
if result.returncode:
    print(text[-2400:])
    result.check_returncode()
rows=re.findall(r'test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored',text)
assert rows and sum(int(r[0]) for r in rows)>0
evidence=json.loads((base/'combined.json').read_text())
evidence['worker_with_fifo']=dict(command=cmd,passed=sum(int(r[0]) for r in rows),
    failed=sum(int(r[1]) for r in rows),ignored=sum(int(r[2]) for r in rows))
print(evidence['worker_with_fifo'])
(base/'combined.json').write_text(json.dumps(evidence,indent=2)+'\n')
