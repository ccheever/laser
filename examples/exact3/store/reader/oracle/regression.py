"""Test the K in this directory against the committed vectors, with no Rust
tree present. kmutate runs it in each mutated copy (KMUTATE_ROOT).

1. Join the K, build it natively and replay oracle/vectors.bin.gz through
   oracle/replay.rs, which only passes bytes to K and compares answers.
2. Run the K tests: the unit tests, the boundary tests, the budget sweeps
   (oracle/budget.lsrk) and the part-range vectors in oracle/vectors.lsrk.gz.
"""
import gzip, os, re, subprocess, sys, tempfile
from pathlib import Path

laser = os.environ['LASER']
sources = ('vendor/base/006/text.lsrk selector.lsrk types.lsrk core.lsrk log.lsrk run.lsrk '
           'manifest.lsrk directory.lsrk heads.lsrk frames.lsrk walk.lsrk parts.lsrk native.lsrk').split()
library = '\n'.join(Path(n).read_text() for n in sources)
with tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR')) as tmp:
    t = Path(tmp)
    (t / 'full.lsrk').write_text(library)
    subprocess.run([laser, 'build', t / 'full.lsrk', '--release', '--target=native64',
                    '--emit-abi', t / 'full', '--static-lib', t / 'libfull.a'],
                   check=True, stdout=subprocess.DEVNULL)
    env = dict(os.environ, KABI=str(t / 'full/full.rs'))
    subprocess.run(['rustc', '-O', '--edition=2021', '-C', 'panic=abort', 'oracle/replay.rs',
                    '-L', tmp, '-l', 'static=full', '-o', t / 'replay'], check=True, env=env)
    (t / 'vectors.bin').write_bytes(gzip.decompress(Path('oracle/vectors.bin.gz').read_bytes()))
    subprocess.run([t / 'replay', t / 'vectors.bin'], check=True)
    program = library + '\n'.join(Path(n).read_text() for n in
                                  ['reader_tests.lsrk', 'selector_tests.lsrk', 'oracle/boundary.lsrk', 'oracle/budget.lsrk'])
    program += '\n' + gzip.decompress(Path('oracle/vectors.lsrk.gz').read_bytes()).decode()
    tests = re.findall(r'^pub fn (test_\w+)\(\) -> bool:', program, re.M)
    program += '\npub fn regression(start: u32) -> u32:\n\tfacets no_gc, fuel\n'
    for i, name in enumerate(tests, 1):
        program += f'\tif start<={i} and not {name}(): return {i}\n'
    program += '\treturn 0\n'
    (t / 'regression.lsrk').write_text(program)
    failed = int(subprocess.check_output([laser, 'run', t / 'regression.lsrk', '--entry', 'regression', '--', '1'], text=True))
    if failed:
        sys.exit('K test failed: ' + tests[failed - 1])
    print(len(tests), 'K tests passed')
