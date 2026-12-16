"""Verify the active peer alone to locate failures in the lead's join."""
import json, os, subprocess, sys, tempfile
from pathlib import Path

output = Path('active-control.json').resolve()
os.chdir('..')
sys.path.insert(0, 'oracle')
from join import assemble

report = dict(compiler_pin=os.environ['K_PIN'])
with tempfile.TemporaryDirectory() as tmp:
    src = assemble(['active'], Path(tmp), report)
    assert not any(p.startswith('events/') for p in report['sources'])
    for target in ['native64', 'wasm32']:
        p = subprocess.run([os.environ['LASER'], 'verify', src, '--lean',
                            '--target='+target, '--json'], capture_output=True, text=True)
        data = json.loads(p.stdout)
        failures = [r['fn'] for r in data.get('certification_details', []) if r.get('kind')=='cutpoint']
        report[target] = dict(exit=p.returncode, ok=data['ok'], cutpoints=failures,
                              first_errors=data.get('certification_errors', [])[:6])
        print(target, p.returncode, failures, flush=True)
output.write_text(json.dumps(report, indent=2)+'\n')
sys.exit(int(any(report[t]['exit'] for t in ('native64','wasm32'))))
