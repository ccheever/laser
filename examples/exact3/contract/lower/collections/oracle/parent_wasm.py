"""Run the five shared-service tests on the lead's combined Wasm join."""
from pathlib import Path
import os
import re
import subprocess
import sys

here = Path(__file__).resolve().parent
parent, build = (Path(arg).resolve() for arg in sys.argv[1:])
# Reuse the exact cases replayed against the standalone library.
replay = (build/'parity.lsrk').read_text()
start = replay.index((here/'jobs.lsrk').read_text())
end = replay.index('\npub fn test_cl_col_', replay.index('pub fn test_cl_col_envelope_2()', start))
tests = replay[start:end].rstrip()+'\n'
names = re.findall(r'pub fn (test_cl_\w+)\(', tests)
assert names == ['test_cl_col_reports', 'test_cl_col_job',
                 'test_cl_col_envelope_0', 'test_cl_col_envelope_1', 'test_cl_col_envelope_2']
source = (parent/'combined.lsrk').read_text()
(parent/'suite.lsrk').write_text(source+'\n'+tests.replace('pub fn test_cl_', '@export_abi\npub fn test_cl_'))
exports = [arg for name in names for arg in ('--wasm-export', 'laser_'+name)]
subprocess.run([os.environ['LASER'], 'build', 'suite.lsrk', '--target=wasm32',
                '--release', '--lean', *exports], cwd=parent, check=True)
subprocess.run(['node', here/'wasm.js', str(len(names))], cwd=parent, check=True)
