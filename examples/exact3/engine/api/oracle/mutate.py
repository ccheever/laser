"""Run independent source mutations against the same three-arm tests."""
import os
from pathlib import Path
import subprocess

scratch = Path(os.environ['LANE_ROOT']) / 'scratch'
source = (scratch / 'api.lsrk').read_text()
mutants = [
    ("inactive rectangle", "f.segment_count>3 and", "f.segment_count>=0 and"),
    ("safe edge", "not ea_nonnegative(e.top)", "not ea_finite(e.top)"),
    ("region fallback", "if region==4: return regions.e", "if region==4: return regions.d"),
    ('negative zero', 'or bits==0x8000000000000000', 'or bits==1'),
    ('observed validity', 'or b.ingress==0: return ea_absent()', ': return ea_absent()'),
]
for label, before, after in mutants:
    assert source.count(before) == 1, label
    path = scratch / 'mutant.lsrk'
    path.write_text(source.replace(before, after))
    run = subprocess.run([os.environ['LASER'], 'test', path, '--target=native64'],
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    print(label, run.stdout[:350])
    assert run.returncode and 'test_ea_' in run.stdout, label
