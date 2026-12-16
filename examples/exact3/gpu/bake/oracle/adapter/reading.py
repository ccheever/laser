"""Compare both instrumented clocks with a recording process in place of spirv-val."""
from pathlib import Path
import hashlib, json, os, re, shutil, subprocess, sys

s=Path(os.environ['S'])
rust=Path(os.environ['RUST_TREE'])/'gpu'
overlay=s/'overlay'
src=Path('bake/examples/bake_vulkan_reading.rs')
sample=overlay/src
stock=(rust/src).read_text()
live=sample.read_text()
pin=Path('oracle/adapter/reading.json')
entry=dict(calls=re.findall(r'\b(gb_\w+)\(',live),sha256=hashlib.sha256(live.encode()).hexdigest())
if sys.argv[1:]==['--record']:
    pin.write_text(json.dumps(entry,indent=2)+'\n')
    sys.exit()
assert entry==json.loads(pin.read_text())
assert entry['calls']
reference=s/'fixture-reference'
if reference.exists(): shutil.rmtree(reference)
shutil.copytree(rust,reference,ignore=shutil.ignore_patterns('target','.git'))

def build(root,label,text):
    # Keep the host clock call in the actual adapter, substituting only
    # the nondeterministic clock sample for these paired executions.
    clock=stock[stock.index('SystemTime::now()'):stock.index('as u64;')+6]
    assert text.count(clock)==1
    (root/src).write_text(text.replace(clock,'18446744073709551584u64').replace('    time::{SystemTime, UNIX_EPOCH},\n',''))
    mir=s/(label+'.mir')
    subprocess.run(['cargo','rustc','--manifest-path',root/'Cargo.toml','--offline','--locked',
                    '-p','exact-gpu-bake','--features','vulkan','--example','bake_vulkan_reading',
                    '--','--emit=mir='+str(mir)],check=True)
    return {c for c in entry['calls'] if c+'(' in mir.read_text()}

def run(label):
    folder=s/label
    if folder.exists(): shutil.rmtree(folder)
    binary=Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples/bake_vulkan_reading'
    subprocess.run([binary,folder],env=dict(os.environ,EXACT_SPIRV_VAL=str(s/'validator-3')),check=True)
    return {p.name:p.read_bytes() for p in folder.iterdir()}

try:
    assert not build(reference,'original-example',stock)
    expected=run('original-files')
    assert not build(overlay,'rust-example',stock)
    assert build(overlay,'mixed-example',live)==set(entry['calls'])
    actual=run('mixed-files')
    assert actual and expected.keys()==actual.keys()
    for name,data in expected.items():
        assert actual[name]==data,name
    summary=dict(files=len(actual),bytes=sum(map(len,actual.values())),validator='recording process',
                 clock='fixed near u64::MAX',substitution_refused=True,calls=entry['calls'])
    print(summary)
    (s/'reading.json').write_text(json.dumps(summary))
finally:
    sample.write_text(live)
