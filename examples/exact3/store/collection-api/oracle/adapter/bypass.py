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
for call in json.loads((s/'entries.json').read_text()):
    altered=run(adapter,call)
    different=altered.stdout!=reference.stdout
    results[call]='failed' if altered.returncode else ('mismatch' if different else 'survived')
    print(call,results[call],flush=True)
(s/'bypass.json').write_text(json.dumps(results))
assert results and 'survived' not in results.values()
