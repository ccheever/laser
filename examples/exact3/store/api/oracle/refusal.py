"""Exercise the published file as a sibling import without the API join."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from test_report import complete

shared = Path(__file__).resolve().parents[1]/'shared'
module, tests = 'refusal.lsrk', 'refusal_tests.lsrk'
for name in (module, tests):
    shutil.copyfile(shared/name, name)


def laser(*args):
    return subprocess.check_output([os.environ['LASER'], *args], text=True)


result = json.loads(laser('test', tests, '--json'))
complete(result, tests)
assert result['ok'] and result['passed'] > 0
report = dict(sha256=hashlib.sha256(Path(module).read_bytes()).hexdigest(),
              passed=result['passed'], arms=result['arms'], wasm32='skipped (no wasm-ld)')
for target in ('native64', 'wasm32'):
    proof = json.loads(laser('verify', module, '--lean', '--target='+target, '--json'))
    assert proof['ok'] and proof['lean_certify_ok']
    report[target+'_lean'] = dict(approved=proof['lean_approved_sites'], total=proof['lean_total_sites'])
if sys.argv[1] == 'yes':
    laser('build', tests, '--release', '--lean', '--target=wasm32', '-o', 'refusal.wasm')
    names = ['laser_'+t['name'] for t in result['entries'][0]['tests']]
    report['wasm32'] = int(subprocess.check_output([
        'node', shared.parent/'oracle/refusal.js', 'refusal.wasm', *names]))
    assert report['wasm32'] == result['passed']
Path('sapi-shared.json').write_text(json.dumps(report, indent=2)+'\n')
print('SapiRefusal imports', report)
