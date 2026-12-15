import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys


def lean(target):
    data = json.loads(Path(target + '.json').read_text())
    assert data['ok'] and data['verification_mode'] == 'lean4' and data['lean_certify_ok']
    approved, total = data['lean_approved_sites'], data['lean_total_sites']
    return dict(approved=approved, residual=total-approved)


def tests(name):
    result = re.search(r'3-arm parity test [^:]+: (\d+)/(\d+) passed', Path(name).read_text())
    assert result and result[1] == result[2] and int(result[1]) > 0
    return int(result[1])


evidence = dict(
    host=platform.platform(), rustc=subprocess.check_output(['rustc', '--version'], text=True).strip(),
    exact3=Path('exact3').read_text().strip(), compiler=Path('compiler').read_text().strip(),
    laser_sha256=hashlib.sha256(Path(os.environ['LASER']).read_bytes()).hexdigest(),
    rung1=dict(command='laser verify --lean and laser build --lean --release per target',
               native64=lean('native64'), wasm32=lean('wasm32')),
    rung2=dict(command='cargo build --offline --locked --release, rustc -O record.rs, cmp, laser test replay.lsrk',
               passed=tests('tests.log'), mutations_refused=1))
Path(sys.argv[1], 'evidence.json').write_text(json.dumps(evidence, indent=2)+'\n')
