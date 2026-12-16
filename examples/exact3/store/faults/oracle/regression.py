"""Run committed Rust oracle examples against the local K implementation,
with no Rust tree present. kmutate runs it in each mutated copy.

1. Build the joined K natively and replay the committed Rust traces through
   it: oracle/disk.bin.gz (370 disk traces, oracle/replay.rs) and
   oracle/cuts.bin.gz (native cut streams, oracle/cut_replay.rs), and the
   sf_advance transcripts of the adapter's explore runs, which the original
   Rust tests accepted (oracle/advance.bin.gz, oracle/advance_replay.rs).
2. Run the K tests, the native-only limits (oracle/limits.lsrk) and
   oracle/vectors.lsrk.gz (faultsv, diskmut, cutv, small).
"""
import gzip
import os
from pathlib import Path
import re
import subprocess
import tempfile

sources = """masks.lsrk generated.lsrk types.lsrk disk.lsrk paths.lsrk crash.lsrk snapshot.lsrk vendor/base/006/text.lsrk utf8.lsrk components.lsrk names.lsrk native.lsrk images.lsrk explorer.lsrk view.lsrk driver.lsrk subject.lsrk traversal.lsrk
masks_tests.lsrk driver_tests.lsrk subject_tests.lsrk""".split()
program = '\n'.join(Path(name).read_text() for name in sources)
program += '\n' + Path('oracle/limits.lsrk').read_text()
program += gzip.decompress(Path('oracle/vectors.lsrk.gz').read_bytes()).decode()
tests = re.findall(r'^pub fn (test_\w+)\(\) -> bool:', program, re.M)
assert tests
program += '\npub fn regression(start: u32) -> u32:\n\tfacets no_gc, fuel\n'
for i, name in enumerate(tests, 1):
    program += f'\tif start<={i} and not {name}(): return {i}\n'
program += '\treturn 0\n'

impl = sources[:sources.index('masks_tests.lsrk')]
with tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR')) as tmp:
    t = Path(tmp)
    (t / 'cut.lsrk').write_text('\n'.join(Path(name).read_text() for name in impl))
    subprocess.run([os.environ['LASER'], 'build', t / 'cut.lsrk', '--release', '--target=native64',
                    '--emit-abi', t / 'cut', '--static-lib', t / 'libcut.a'],
                   check=True, stdout=subprocess.DEVNULL)
    (t / 'faults').mkdir()
    (t / 'faults/faults.rs').write_text((t / 'cut/cut.rs').read_text())
    (t / 'libfaults.a').write_bytes((t / 'libcut.a').read_bytes())
    env = dict(os.environ, S=tmp)
    for name in 'disk', 'cuts', 'advance':
        (t / (name + '.bin')).write_bytes(gzip.decompress(Path(f'oracle/{name}.bin.gz').read_bytes()))
    for source, lib, args in ('replay.rs', 'faults', [t / 'disk.bin']), ('cut_replay.rs', 'cut', []), ('advance_replay.rs', 'cut', [t / 'advance.bin']):
        subprocess.run(['rustc', '-O', '--edition=2021', '-C', 'panic=abort', 'oracle/' + source,
                        '-L', tmp, '-l', 'static=' + lib, '-o', t / (lib + '-replay')], check=True, env=env)
        last = subprocess.run([t / (lib + '-replay'), *args], check=True, stdout=subprocess.PIPE, text=True).stdout.splitlines()[-1]
        print(last)
    joined = Path(tmp) / 'regression.lsrk'
    joined.write_text(program)
    result = subprocess.check_output(
        [os.environ['LASER'], 'run', joined, '--entry', 'regression', '--', '1'], text=True)
    failed = int(result)
    if failed:
        raise SystemExit('mismatch in ' + tests[failed-1])
    print(len(tests), 'committed vectors matched')
