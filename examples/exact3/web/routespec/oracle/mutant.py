"""Rejoin the copied production sources in place of the checked ones and
replay every vector against a fresh wasm32 build.

The unchanged copy is compiled and replayed through the same path as a
mutant, so kmutate's baseline run fails (and the sweep stops) whenever this
harness cannot build or join a copy. A harness fault can then never be
mistaken for a refused mutation."""
import os, re, subprocess, sys, tempfile, shutil
from pathlib import Path
root=Path(os.environ['ROUTESPEC_ROOT'])
sys.path.insert(0,str(root/'oracle'))
from check import splits, replay, json
joined=Path(os.environ['ROUTESPEC_LIB'])
name=sys.argv[1]
def chunk(path):
    body='\n'.join(l for l in path.read_text().splitlines() if not l.startswith('from "'))
    return re.sub(r'^\t+',lambda m:'  '*len(m[0]),body,flags=re.M)

paths=[Path(line) for line in Path('order').read_text().splitlines() if '/' not in line]
assert Path(name) in paths
production=(joined/'webjoined.lsrk').read_text()
original='\n'.join(chunk(root/p) for p in paths)+'\n'
assert production.count(original)==1, 'the joined program does not hold the routespec sources'
copied='\n'.join(chunk(p) for p in paths)+'\n'
tests=replay(Path('oracle/plans.bin'))
tests+=(splits(json.loads(Path('oracle/split.json').read_text()))+Path('oracle/refusal.lsrk').read_text()).expandtabs(2)
src=production.replace(original,copied)+tests
if original==copied:
    assert src==(joined/'vectors.lsrk').read_text(), 'committed tests differ from the checked replay'
scratch=tempfile.TemporaryDirectory(dir=joined)
folder=Path(scratch.name)
for dep in re.findall(r'^from "([^"]+)" import ',production,re.M):
    shutil.copyfile(joined/dep,folder/dep)
target=folder/'mutant.wasm'
program=folder/'mutant.lsrk'
program.write_text(src)
# A build that fails for want of disk space says nothing about the
# mutant: wait and retry, then exit 99, which sweep.py treats as a harness
# failure and never as a refusal.
import time
for attempt in range(6):
    built=subprocess.run([os.environ['LASER'],'build',program,'--dev','--lean','--target=wasm32','-o',target],
                         capture_output=True,text=True)
    if built.returncode==0 or 'No space left' not in built.stdout+built.stderr:
        break
    time.sleep(60)
else:
    sys.exit(99)
sys.stdout.write(built.stdout[-2000:])
sys.stderr.write(built.stderr[-2000:])
if built.returncode:
    sys.exit(1)
subprocess.run(['node','oracle/wasm.mjs',target,str(src.count('pub fn test_web_routespec_'))],check=True)
