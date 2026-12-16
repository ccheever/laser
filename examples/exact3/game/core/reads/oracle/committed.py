"""Run inside the kmutate copy. Only shared, unmutated providers come from core."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from parity import completed
from vectors import assemble, home, sources

core = Path(os.environ.get('READ_CORE', home.parent)).resolve()
if 'KMUTATE_ROOT' in os.environ:
    assert home == Path(os.environ['KMUTATE_ROOT']).resolve()
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as work:
    os.chdir(work)
    shutil.copyfile(home/'oracle/trace.txt', 'trace.txt')
    source = assemble(sources(core), (home/'oracle/clock.txt').read_text().splitlines())
    report = subprocess.check_output(
        [os.environ['LASER'], 'test', 'tests.lsrk', '--target=native64', '--json'], text=True)
    count, failures = completed('tests.lsrk', source, report)
    assert not failures, failures
    print(f'{count} three-arm tests passed')
