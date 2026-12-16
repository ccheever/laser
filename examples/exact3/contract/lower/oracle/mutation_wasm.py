"""Run just the numbered Rust vector blocks for the selected families."""
from pathlib import Path
import os
import re
import subprocess
import tempfile
from cli import reachable


def fixed_vectors(source):
    entry = re.compile(r'^pub fn (test_cl_\w+_\d+)\(', re.M)
    names = entry.findall(source)
    if not names:
        raise ValueError('no generated vector blocks for mutated file')
    source = reachable(source,names)
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
        (Path(work)/'suite.lsrk').write_text(entry.sub(r'@export_abi\n\g<0>',source))
        exports = [arg for name in names for arg in ('--wasm-export','laser_'+name)]
        subprocess.run([os.environ['LASER'],'build','suite.lsrk','--target=wasm32',
                        '--dev','--lean',*exports],cwd=work,check=True)
        subprocess.run(['node',Path(__file__).with_name('shared_wasm.js'),str(len(names))],
                       cwd=work,check=True,timeout=30)
