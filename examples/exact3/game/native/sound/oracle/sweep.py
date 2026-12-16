"""Run only the tests that reach the mutated file, retaining their callees."""
import os, re, subprocess, sys, tempfile
from pathlib import Path
functions={}
source={}
for path in Path('order').read_text().split()+['oracle/vectors.lsrk']:
    for match in re.finditer(r'^(?:(?:pub )?(?:fn|record|const) (\w+)[^\n]*\n(?:[ \t]+[^\n]*\n|\n|//[^\n]*\n)*)',Path(path).read_text()+'\n',re.M):
        key=match[1]
        assert key not in functions
        functions[key]=match[0]
        source[key]=path
def closure(names):
    current=set(names)
    while True:
        deps=set(re.findall(r'\b\w+\b',''.join(functions[name] for name in current))) & functions.keys()
        if deps<=current: return current
        current.update(deps)
changed={name for name in source if source[name]==sys.argv[1]}
tests=[k for k in functions if k.startswith('test_') and closure([k]) & changed]
assert tests
used=closure(tests)
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as work:
    path=Path(work)/'sweep.lsrk'
    fields=Path('fields.lsrk')
    (path.parent/fields).write_bytes(fields.read_bytes())
    imports=[line for file in Path('order').read_text().split() for line in Path(file).read_text().splitlines() if line.startswith('from "fields.lsrk"')]
    body="".join(functions[k] for k in used)
    imports=[line for line in imports if any(name in body for name in line.split("import ")[1].split(", "))]
    path.write_text('\n'.join(imports)+'\n'+'\n'.join(v for k,v in functions.items() if k in used))
    subprocess.run([os.environ['LASER'],'test',path],check=True)
    contracts={'fifo.lsrk':'contracts','turns.lsrk':'turn_contracts','block.lsrk':'block_contracts','publish.lsrk':'publish_contracts'}
    if sys.argv[1] in contracts:
        probes=Path('oracle',contracts[sys.argv[1]]+'.lsrk').read_text()
        path.write_text(path.read_text()+'\n'+probes)
        for name in re.findall(r'pub fn (invalid_\w+)',probes):
            p=subprocess.run([os.environ['LASER'],'run',path,'--entry',name],capture_output=True,text=True)
            assert p.returncode==1 and 'Native(4)' in p.stderr,(name,p.stderr)
