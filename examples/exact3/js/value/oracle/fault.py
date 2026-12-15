"""Join the copy under test and replay the committed Rust calls without Cargo."""
import gzip
import os
from pathlib import Path
import re
import resource
import subprocess
import sys
import tempfile
from join import join

def run(*args):
    subprocess.run(args, check=True)

def main(work):
    source = join() + Path('oracle/abi.lsrk').read_text()
    k = work/'fault.lsrk'
    k.write_text(source)
    run(os.environ['LASER'], 'build', k, '--target=native64', '--dev', '--lean',
        '--force-all-checks', '--emit-abi', work, '--static-lib', work/'libfault.a', '--json')
    tests = re.findall(r'^fn (test_jv_\w+)\(\) -> bool:', source, re.M)
    assert tests
    (work/'tests.h').write_text(''.join('CHECK('+name+')\n' for name in tests))
    run('clang', '-std=c11', '-O0', '-ffp-contract=off', '-I', work,
        'oracle/fault.c', work/'libfault.a', '-lm', '-o', work/'run')
    data = gzip.decompress(Path('oracle/vectors.gz').read_bytes())
    resource.setrlimit(resource.RLIMIT_CORE, (0,0))
    if sys.platform.startswith('linux'):
        resource.setrlimit(resource.RLIMIT_AS, (512<<20,512<<20))
    subprocess.run([work/'run'], input=data, check=True, timeout=25)

if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as tmp:
        main(Path(tmp))
