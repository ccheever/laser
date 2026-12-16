"""kmutate copies the oracle directory. Read the production providers in place."""
import os
from pathlib import Path
import subprocess
import sys

plan = Path(os.environ['CP_REGION_PLAN'])
sys.path[:0] = [str(plan),str(plan/'oracle')]
import re
import replay

stem, = sys.argv[1:]
tsv = Path(stem+'.tsv').read_text() if stem!='pages' else None
if stem=='pages':
    import paging
    source = paging.suite(plan)
elif stem=='nan':
    source = replay.nan(tsv,plan)
elif stem=='division':
    source = replay.division(tsv)
else:
    assert stem=='steps'
    source,_ = replay.steps(tsv)
path = 'case.lsrk'
Path(path).write_text(source)
n = len(re.findall(r'^pub fn test_\w+\(',source,re.M))
subprocess.run([os.environ['LASER'],'build',path,'--release','--target=wasm32',
                '--wasm-ld-arg','-zstack-size=1048576','-o','case.wasm'],check=True)
subprocess.run(['node',plan/'oracle/wasm.js','case.wasm','--suite',path,str(n)],check=True)
