"""Supplemental check of the fields group's K receivers for presentation actions."""
import os
from pathlib import Path
import runpy
import subprocess
from join import join

native = Path(__file__).resolve().parents[1]
os.chdir(native)
body = join(Path('modules').read_text().split())
check = Path('oracle/effects_join.lsrk').read_text()
os.chdir('../fields')
fields = runpy.run_path('oracle/join.py')
body += fields['scene'] + fields['join']('effects', 'oracle/effects_test')
out = Path(os.environ['CARGO_TARGET_DIR']) / 'native'
out.mkdir(exist_ok=True)
path = out / 'native_fields.lsrk'
path.write_text(body + '\n' + check)
subprocess.run([os.environ['LASER'], 'test', path], check=True)
