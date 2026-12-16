"""Measure the unchanged release workload in fresh Linux processes."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

def measure(binary):
    cmd = ['/usr/bin/time', '-f', 'peak_kib=%M seconds=%e', binary,
           '--ignored', '--test-threads=1', '--show-output']
    p = subprocess.run(cmd, text=True, capture_output=True, check=True)
    assert 'test result: ok. 2 passed' in p.stdout
    output = (p.stdout+p.stderr).splitlines()
    return dict(usage=next(line for line in output if line.startswith('peak_kib=')),
                results=[line for line in output if line.startswith(('cell=', 'verdict '))])

stock, joined = map(Path, sys.argv[1:])
samples=[]
for label, exe in [('rust',stock), ('joined',joined), ('joined',joined), ('rust',stock)]:
    result=measure(exe)
    assert result['results']
    samples.append(dict(arm=label, sha256=hashlib.sha256(exe.read_bytes()).hexdigest(), **result))
print(json.dumps(samples, indent=2))
