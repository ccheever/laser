"""Refuse each bypass by observable differences from a stock public client."""
import json, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path
s=Path(os.environ['S'])
def compile_probe(name,artifacts):
    exe=s/name
    subprocess.run([sys.executable,'oracle/link.py','oracle/adapter/probe.rs','-L',str(s/'native'),'-o',exe],
        check=True,env=dict(os.environ,CA_ARTIFACTS=artifacts))
    return exe
def run(exe,skip=''):
    return subprocess.run([exe],env=dict(os.environ,CA_SKIP=skip),capture_output=True,timeout=60)
reference=run(compile_probe('stock-probe','artifacts.jsonl'))
assert reference.returncode==0,reference.stderr
adapter=compile_probe('adapter-probe','integrated.jsonl')
normal=run(adapter)
assert normal.returncode==0 and normal.stdout==reference.stdout,(normal.stderr,normal.stdout,reference.stdout)
def effect(exe, call):
    altered=run(exe,call)
    different=altered.stdout!=reference.stdout
    return 'failed' if altered.returncode else ('mismatch' if different else 'survived')

def skips(inventory, destination):
    expected=Path('oracle/adapter', inventory+'.txt').read_text().splitlines()
    observed=json.loads((s/(inventory+'.json')).read_text())
    assert observed == expected, (inventory, set(expected)-set(observed), set(observed)-set(expected))
    results={}
    for call in expected:
        results[call]=effect(adapter,call)
        print(call,results[call],flush=True)
    (s/destination).write_text(json.dumps(results))
    survivors=[k for k,v in results.items() if v=='survived']
    assert results and not survivors, survivors

skips('entries', 'bypass.json')
skips('sites', 'site-bypass.json')
# Keep only the first differing row. The line includes the iteration and
# the state of the reproducible generator before assembling its input.
count=0
with subprocess.Popen([s/'stock-probe','views'],stdout=subprocess.PIPE) as rust, \
     subprocess.Popen([adapter,'views'],stdout=subprocess.PIPE) as k:
    for line in rust.stdout:
        actual=k.stdout.readline()
        if line!=actual:
            rust.kill()
            k.kill()
            raise AssertionError((line,actual))
        count+=1
    assert not k.stdout.readline()
assert rust.returncode==k.returncode==0 and count>=1000000
print(count,'generated inputs for each source traversal')
(s/'views.count').write_text(str(count))

# S1 replaces just reads after instrumentation. is_valid still calls K.
# Keep the real adapter intact and give the seeded crate its own target.
with tempfile.TemporaryDirectory(dir=s) as temp:
    tmp=Path(temp)
    work=tmp/'fallback'
    shutil.copytree(s/'integrated',work,symlinks=True)
    file=work/'collection-api/src/evolution.rs'
    stock=Path(os.environ['RUST_TREE'])/'store/collection-api/src/evolution.rs'
    method=r'pub (?:const )?fn reads\(self, version: u32\) -> bool \{.*?\n    \}'
    original=re.search(method,stock.read_text(),re.S)[0].replace('const fn','fn')
    seeded,n=re.subn(method,original,file.read_text(),flags=re.S)
    assert n==1 and 'ca_format_query(' in seeded
    file.write_text(seeded)
    with (s/'fallback.jsonl').open('w') as stream:
        subprocess.run(['cargo','test','--release','--offline','--locked','--no-run',
                        '-p','exact-collection-api','--message-format=json'],
                       cwd=work,env=dict(os.environ,CARGO_TARGET_DIR=str(tmp/'build')),
                       stdout=stream,check=True)
    fallback=compile_probe('fallback-probe','fallback.jsonl')
    same=run(fallback)
    assert same.returncode==0 and same.stdout==reference.stdout
    entry=effect(fallback,'ca_format_query')
    site=effect(fallback,'evolution.rs:reads:ca_format_query:1')
    assert entry!='survived' and site=='survived', (entry,site)
    (s/'fallback.json').write_text(json.dumps(dict(entry=entry,site=site)))
    print('S1 detected: skipping reads had no effect on the Rust fallback')
