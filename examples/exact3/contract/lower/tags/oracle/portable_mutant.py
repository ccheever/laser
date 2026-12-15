"""Replay the visitor fixtures in a scratch Wasm module for kmutate."""
from pathlib import Path
import os
import re
import subprocess
import sys
import tempfile

from check import code, oracle, replay, tests

cases = tests((oracle/'vectors.tsv').read_text())
# All consumers of the attribute stream and syntax topology.
families = ('list', 'wrap', 'flex', 'multicol', 'host', 'link')
if sys.argv[1:] == ['roles']:
    families = ('role',)
elif sys.argv[1:] == ['tables']:
    families = tuple(cases)
suite = code() + replay({tag: cases[tag] for tag in families})
suite = suite.replace('pub fn test_cl_tags_', '@export_abi\npub fn test_cl_tags_')
names = re.findall(r'^pub fn (test_cl_tags_\w+)\(',suite,re.M)
assert names
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
    (Path(work)/'suite.lsrk').write_text(suite)
    subprocess.run([os.environ['LASER'],'build','suite.lsrk','--target=wasm32',
                    '--dev','--lean',*[arg for name in names for arg in
                                     ('--wasm-export','laser_'+name)]],
                   cwd=work,check=True)
    subprocess.run(['node',oracle/'wasm.js',str(len(names))],cwd=work,check=True,timeout=30)
