"""Run only the example Cargo reports building in this specific workspace."""
import json, os, subprocess, sys
from pathlib import Path

s = Path(os.environ['EC_DIR'])
name = sys.argv[1]
src = Path(os.environ['EC_WORK'])/'engine/cost/examples/ec_vectors.rs'
binary = []
paths = []
for line in (s/f'{name}.log').read_text().splitlines():
    if not line.startswith('{"reason":'):
        continue
    event = json.loads(line)
    if event['reason']=='build-script-executed' and 'static=ec' in event['linked_libs']:
        paths.extend(event['linked_paths'])
    if event['reason']=='compiler-artifact' and Path(event['target']['src_path'])==src:
        binary.append(event['executable'])
assert paths == (['native='+str(s)] if name=='adapter' else []), ('unexpected archive paths',paths)
assert len(binary)==1 and binary[0], binary
with (s/f'{name}.jsonl').open('w') as output:
    subprocess.run(binary,stdout=output,check=True)
