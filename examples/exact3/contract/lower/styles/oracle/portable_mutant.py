"""Audit a single source in a temporary copy using its Rust fixture families."""
from pathlib import Path
import os
import re
import subprocess
import sys
import tempfile

from check import body_code, oracle, prefix_code, replay, tests

from mutation_families import audit_families, families

cases = tests((oracle/'vectors.tsv').read_text())
audit_families((oracle.parent/'sources.txt').read_text().splitlines(), cases)
suite = prefix_code()+body_code()+replay({k: cases[k] for k in families[sys.argv[1]]})
if sys.argv[2:]==['--fast']:
    from mutation_wasm import fixed_vectors
    fixed_vectors(suite)
    sys.exit(0)
suite = suite.replace('pub fn test_cl_styles_', '@export_abi\npub fn test_cl_styles_')
names = re.findall(r'^(?:pub )?fn (test_\w+)\(',suite,re.M)
assert names
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
    (Path(work)/'suite.lsrk').write_text(suite)
    subprocess.run([os.environ['LASER'],'build','suite.lsrk','--target=wasm32',
                    '--dev','--lean',*[arg for name in names for arg in
                                     ('--wasm-export','laser_'+name)]],
                   cwd=work,check=True)
    subprocess.run(['node',oracle/'wasm.js',str(len(names))],cwd=work,check=True,timeout=30)
