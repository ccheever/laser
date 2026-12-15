import os
import subprocess
from pathlib import Path

scratch = Path(os.environ['LANE_ROOT']) / 'scratch'
code = (scratch / 'color.lsrk').read_text()
for before, after, test in [
    ('d<=0.0', 'd<0.0', 'hue_arcs'),
    ('0x01ff0000', '0x01ff0001', 'named'),
]:
    assert before in code
    path = scratch / 'seed.lsrk'
    path.write_text(code.replace(before, after, 1))
    p = subprocess.run([os.environ['LASER'], 'test', path, '--target=native64'],
                       capture_output=True, text=True)
    assert p.returncode and 'FAIL test_color_' + test in p.stdout+p.stderr, p.stdout+p.stderr
    print('Rejected', before, '->', after, 'by', test)
