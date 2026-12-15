import os,re
from pathlib import Path
tests=Path(os.environ['LANE_ROOT'],'rust/game/steer/tests')
cases=set()
for p in tests.rglob('*.rs'):
    cases.update(re.findall(r'Limits::new\(([0-9.]+|f32::\w+), ([0-9.]+|f32::\w+), (\d+)\)',p.read_text()))
Path(os.environ['S'],'limits.rs').write_text('['+','.join('('+','.join(row)+')' for row in sorted(cases))+']')
