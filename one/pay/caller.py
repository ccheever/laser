"""Hold the reader's copy contract fixed, then give it the scanner's mistake."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from variants import HERE, LASER, generate, replace
from mutations import mutate


def examine(folder, shared):
    src = generate(folder, 'checked16')
    scanner = folder / 'scanner.lsr'
    code = mutate(scanner.read_text(), 'shared-wrong')
    assert code == (HERE / 'mutation_results/shared-wrong.scanner.lsr').read_text()
    scanner.write_text(code)
    reader = folder / 'read.lsr'
    if shared:
        txt = replace(reader.read_text(), ' and c >= 32\n', '\n')
        reader.write_text(replace(txt, ' or text[stop] < 32\n', '\n'))
    env = dict(os.environ, LASER_CACHE=str(folder / 'cache'))
    named = ['scanner.find', 'plain_end', 'segment', 'copy_segment', 'string']
    cmd = [sys.executable, '-B', LASER, 'stops', src, *named, '--seconds', '12', '--jobs', '2']
    run = subprocess.run(cmd, capture_output=True, text=True, env=env, timeout=120)
    out = (run.stdout + run.stderr).replace(str(folder), 'READER').strip()
    if shared:
        assert run.returncode == 0 and '5 of 5 functions fail no check' in out, out
    else:
        assert run.returncode == 1 and 'string:' in out and 'copy_segment needs each c' in out, out
    return dict(shared_copy_error=shared, status=run.returncode, selection=named, result=out)


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as d:
        print(json.dumps([examine(Path(d) / str(v), v) for v in (False, True)], indent=2))
