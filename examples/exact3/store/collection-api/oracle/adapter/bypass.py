"""Refuse each bypass by observable differences from a stock public client."""
import json, os, subprocess, sys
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
results={}
entries=json.loads((s/'entries.json').read_text())
assert entries==Path('oracle/adapter/entries.txt').read_text().splitlines(),entries
for call in entries:
    altered=run(adapter,call)
    different=altered.stdout!=reference.stdout
    results[call]='failed' if altered.returncode else ('mismatch' if different else 'survived')
    print(call,results[call],flush=True)
(s/'bypass.json').write_text(json.dumps(results))
assert results and 'survived' not in results.values()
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
