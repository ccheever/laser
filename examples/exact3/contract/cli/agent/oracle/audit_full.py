"""Run a single module's remaining test arms after the Wasm vector stage."""
import json
import os
from pathlib import Path
import subprocess
import sys
from wasm import cases

path = Path(sys.argv[1]+'_test.lsrk')
result = subprocess.run([os.environ['LASER'], 'test', path, '--pilot-fuel', '200000000',
                         '--json'], check=True, stdout=subprocess.PIPE)
report = json.loads(result.stdout)
entry, = report['entries']
assert report['ok'] and not report['failed'] and not report['entry_errors']
assert set(report['arms']) == {'native-o3','native-asan-ubsan','pilot'}
assert entry['path'] == str(path) and entry['status'] == 'complete'
assert [t['name'] for t in entry['tests'] if t['status']=='passed'] == cases(path)
