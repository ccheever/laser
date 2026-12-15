"""Exercise the shared engine FIFO and posted-input carrier at wraparound."""
from pathlib import Path
import re
import shutil
import subprocess
import sys

import records


def probe(c):
    probe = c.scratch / 'carrier'
    probe.mkdir(exist_ok=True)
    shutil.copy('types.lsrk', probe)
    body = '\n'.join(Path(name).read_text() for name in ('engine/queue.lsrk', 'state/clock_arm.lsrk'))
    tests = Path('state/oracle/ring.lsrk').read_text()
    deps = subprocess.check_output([
        sys.executable, '-B', '-c',
        "import sys;sys.path.insert(0,'oracle');import join;print(join.deps(sys.stdin.read()))"],
        cwd='state', input=body + '\n' + tests, text=True)
    names = sorted(records.fields().keys() & set(re.findall(r'\b\w+\b', body)))
    imports = 'from "types.lsrk" import ' + ', '.join(names) + '\n'
    source = probe / 'transfer.lsrk'
    source.write_text(imports + deps + '\n' + body + '\n' + tests)
    result = c.run(c.laser, 'test', source)
    assert '1/1 passed' in result, result
    print(result.strip(), flush=True)
    return dict(command='laser test transfer.lsrk', records=names, passed=1)
