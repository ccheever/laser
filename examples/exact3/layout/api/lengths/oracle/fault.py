"""Run from the lengths directory of kmutate's copy."""
import lzma, os, re, subprocess, tempfile
from pathlib import Path

root = Path.cwd()
if 'KMUTATE_ROOT' in os.environ:
    assert root == Path(os.environ['KMUTATE_ROOT']).resolve() / 'lengths'
deps = ['shared', 'vendor/layout/unit/lib', 'core/budget', 'core/ratio', 'core/types', 'core/host']
files = ['../'+p+'.lsrk' for p in deps] + Path('SOURCES').read_text().split()
files += ['oracle/values.lsrk', 'oracle/probe.lsrk', 'oracle/private.lsrk']
source = '\n'.join(Path(p).read_text() for p in files)
tests = re.findall(r'^pub fn (test_la_lengths_\w+)\(\) -> bool:', source, re.M)
assert tests
source += '\n@export_abi\npub fn la_lengths_privates() -> u32:\n'
for i, test in enumerate(tests, 1):
    source += f'\tif not {test}(): return {i}\n'
source += '\treturn 0\n'
with tempfile.TemporaryDirectory() as temp:
    src, wasm, vectors = [Path(temp)/p for p in ('fault.lsrk','fault.wasm','vectors.bin')]
    src.write_text(source)
    vectors.write_bytes(lzma.decompress(Path('oracle/vectors.xz').read_bytes()))
    subprocess.run([os.environ['LASER'],'build',src,'--target=wasm32','--release','--lean','-o',wasm],check=True)
    subprocess.run(['node','oracle/wasm.mjs',wasm,vectors,'private'],check=True,timeout=15)
