"""Extra differential probe after check.sh, using the same native K."""
import os
import shutil
import check

build = check.work
if (build/'params.lsrk').read_text() != check.library():
    raise RuntimeError('Rerun check.sh with the current K sources')
probe = check.target / 'cl_params_mixed'
probe.mkdir(exist_ok=True)
os.environ['TMPDIR'] = str(probe)
os.environ['CL_ADAPTER'] = str(check.oracle/'adapter')
for path in [build/'cargo.log', build/'libparams.a', *build.glob('*.rs')]:
    shutil.copyfile(path, probe/path.name)

# Share the harness imports, ABI and reference excerpts. Only the driver changes.
source = (probe/'generated.rs').read_text()
assert source.count('fn main() {') == 1
driver = source.replace('fn main() {', 'fn original() {')
check.work = probe
check.oracle = probe / 'src'
check.oracle.mkdir(exist_ok=True)
(check.oracle/'mixed.rs').write_text(driver + '\n' + (check.root/'oracle/mixed.rs').read_text())
check.rust('mixed', '-L', '.', '-l', 'static=params')
print(check.run('mixed', './mixed'))
