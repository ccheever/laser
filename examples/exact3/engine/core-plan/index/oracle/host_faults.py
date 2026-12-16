"""Exercise only the edited handoff fragment, with its own input digest."""
import csv
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile

from check import TARGET, evidence
from sources import inline

# Compile the portable program with the actual fragment inserted at the
# same point as the native check. Keep the generated test bed private.
REPLAY = '''
from pathlib import Path
import os, subprocess, sys
fragment = Path("part.lsrk").read_text()
joined = Path("template").read_text().replace("// FRAGMENT", fragment)
Path("case.lsrk").write_text(joined)
subprocess.run([os.environ["LASER"], "build", "case.lsrk", "--dev", "--lean",
                "--target=wasm32", "-o", "case.wasm"],check=True)
proc = subprocess.run(["node","wasm.js","case.wasm","--suite","case.lsrk","1"])
sys.exit(proc.returncode)
'''


def sample(name, template):
    implementation = Path('index/host', name+'.lsrk')
    test = Path('index/oracle', name+'_test.lsrk').read_text()
    assert template.count('// FRAGMENT')==1
    files = {'part.lsrk':inline(implementation), 'template':template+test,
             'wasm.js':Path('oracle/wasm.js').read_text(), 'test.py':REPLAY}
    inputs = [evidence['compiler'],evidence['compiler_sha256'],implementation.read_text(),
              Path(__file__).read_text(),*files.values()]
    digest = hashlib.sha256('\0'.join(inputs).encode()).hexdigest()
    cache = Path('index/oracle', name+'_faults.json')
    if cache.exists() and json.loads(cache.read_text())['sha256']==digest:
        rows = json.loads(cache.read_text())['rows']
    else:
        with tempfile.TemporaryDirectory(dir=TARGET) as tmp:
            root=Path(tmp)/'input'
            root.mkdir()
            for path, text in files.items():
                (root/path).write_text(text)
            output=Path(tmp)/'faults.tsv'
            command='python3 -B test.py'
            import os
            if os.environ.get('LANE_ROOT'):
                command='. "$LANE_ROOT/lane-env.sh" && '+command
            result=subprocess.run(['kmutate', root/'part.lsrk','--root',root,
                '--jobs','2','--max','4','--run',command,'--out',output])
            if result.returncode not in (0,1):
                raise ValueError(name)
            with output.open() as f:
                rows=list(csv.DictReader(f,delimiter='\t'))
            for row in rows:
                row['file']=str(implementation)
            cache.write_text(json.dumps(dict(sha256=digest,rows=rows),indent=2)+'\n')
    assert rows and all(r['result']=='refused' for r in rows), rows
    evidence['rungs']['2'].append(dict(command='kmutate --max 4 --jobs 2 '+str(implementation),
         mutation='shared interface '+name, tried=len(rows), refused=len(rows), sha256=digest))
