"""From pages, run PYTHONPATH=oracle python3 -B repro/run.py."""
import json, os
from pathlib import Path
from check import laser, run
from stage import stage_k

work = Path(os.environ['CARGO_TARGET_DIR']) / 'pages-repro'
work.mkdir(exist_ok=True)
cases = sorted(Path('repro').glob('*.lsrk'))
source = work / 'requests.lsrk'
source.write_text(stage_k(work) + '\n'.join(p.read_text() for p in cases))
report = json.loads(run(laser, 'test', source, '--json'))
print(json.dumps(report))
assert report['ok'] and report['passed'] == len(cases)
