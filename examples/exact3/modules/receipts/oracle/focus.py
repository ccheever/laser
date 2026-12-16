"""Replay only the tests relevant to a single-file mutation before full replay."""
from pathlib import Path
import os, re, subprocess, sys, tempfile
from replay import joined, canonical

private = canonical(Path('oracle/private.lsrk').read_text())
vectors = Path('oracle/vectors.txt').read_text()
target = sys.argv[1]
if target == 'pages.lsrk':
    tests = private[private.index('pub fn test_rc_pages('):]
elif target == 'lib.lsrk':
    groups = re.findall(r'(?m)^pub fn test_rc_[1237]_.*(?:\n[ \t].*)*', vectors)
    tests = '\n'.join(groups) + '\n' + private
else:
    tests = vectors + private
with tempfile.TemporaryDirectory() as tmp:
    source = Path(tmp)/'focus.lsrk'
    source.write_text(joined() + '\n' + tests)
    wasm = source.with_suffix('.wasm')
    subprocess.run([os.environ['LASER'], 'build', source, '--target=wasm32', '--release',
                    '-o', wasm, '--wasm-ld-arg', '-z', '--wasm-ld-arg', 'stack-size=1048576'], check=True)
    result = subprocess.check_output(['node', 'oracle/wasm.js', wasm], text=True)
    assert int(result.split()[-1]) == tests.count('pub fn test_')
