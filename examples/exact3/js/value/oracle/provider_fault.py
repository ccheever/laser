"""Compile the consumer against the mutated sibling from this copy."""
from pathlib import Path
import gzip
import os
import shutil
import subprocess
import tempfile

def run(*args, **kwargs):
    subprocess.run(args, check=True, **kwargs)

with tempfile.TemporaryDirectory() as tmp:
    work = Path(tmp)
    for f in [*Path('shared').glob('*.lsrk'),Path('oracle/provider.lsrk')]:
        shutil.copyfile(f,work/f.name)
    with (work/'value.lsrk').open('a') as f:
        f.write(Path('oracle/provider_private.lsrk').read_text())
    run(os.environ['LASER'],'build','provider.lsrk','--target=native64','--dev','--lean',
        '--force-all-checks','--emit-abi','.','--static-lib','libprovider.a','--json',cwd=work)
    run('clang','-std=c11','-O0','-I',work,'oracle/provider.c',work/'libprovider.a','-lm','-o',work/'run')
    run(work/'run', input=gzip.decompress(Path('oracle/provider.gz').read_bytes()),timeout=25)
