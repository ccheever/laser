"""Cache only this fragment's tests. Run the fast Wasm check before native."""
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

from check import TARGET, evidence
from host_faults import REPLAY
from sources import body, inline


def targeted(name):
    source = Path('index/host', name+'.lsrk')
    test = Path('index/oracle', name+'_test.lsrk').read_text()
    script = REPLAY.replace('subprocess.run([os.environ["LASER"], "build"', '''if "--native" in sys.argv:
    sys.exit(subprocess.call([os.environ["LASER"], "test", "case.lsrk", "--native-timeout-ms", "3600000"]))
subprocess.run([os.environ["LASER"], "build"''')
    files = {'part.lsrk':inline(source), 'template':body(True)+'// FRAGMENT\n'+test,
             'wasm.js':Path('oracle/wasm.js').read_text(), 'test.py':script}
    inputs = [evidence['compiler'],evidence['compiler_sha256'],source.read_text(),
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
            if os.environ.get('LANE_ROOT'):
                command='. "$LANE_ROOT/lane-env.sh" && '+command
            result=subprocess.run(['kmutate',root/'part.lsrk','--root',root,
                '--jobs','2','--max','4','--fast',command,'--run',command+' --native','--out',output])
            if result.returncode not in (0,1) or not output.exists():
                raise ValueError(name)
            with output.open() as f:
                rows=list(csv.DictReader(f,delimiter='\t'))
            for row in rows:
                row['file']=str(source)
            cache.write_text(json.dumps(dict(sha256=digest,compiler=evidence['compiler'],rows=rows),indent=2)+'\n')
    assert rows and all(r['result']=='refused' for r in rows), rows
    evidence['rungs']['2'].append(dict(command='kmutate --fast "python3 -B test.py" --run "python3 -B test.py --native" --max 4 --jobs 2 '+str(source),
            mutation='host '+name, tried=len(rows), refused=len(rows), sha256=digest))
