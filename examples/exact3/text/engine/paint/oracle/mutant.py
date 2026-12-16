"""Run inside kmutate's private copy. Inputs here are all frozen at recording."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys

target=Path('filename').read_text()
body=re.sub(r'^from "[^"]+" import .+$','',Path(target).read_text(),flags=re.M)
Path('verify.lsrk').write_text(Path('prefix').read_text()+body+Path('suffix').read_text())
if sys.argv[1]=='fast':
    subprocess.run([os.environ['LASER'],'build','verify.lsrk','--target=wasm32','--release','--lean',
                    '-o','replay.wasm'],check=True)
    subprocess.run(['node','wasm.mjs'],check=True)
else:
    out=subprocess.check_output([os.environ['LASER'],'test','verify.lsrk','--target=native64',
                                 '--native-timeout-ms','3600000','--json'])
    report=json.loads(out)
    entry,=report['entries']
    assert report['ok'] and report['entry_errors']==0 and entry['status']=='complete'
    assert entry['tests'] and all(t['status']=='passed' for t in entry['tests'])
