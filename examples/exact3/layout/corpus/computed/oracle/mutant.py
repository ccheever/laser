"""Run a copied group's committed vectors on a freshly built Wasm module."""
import os
import runpy
import subprocess
import sys
import tempfile
from pathlib import Path
import json
import lzma

root=Path(os.environ['KMUTATE_ROOT']).resolve()
sys.path.insert(0,str(root/'oracle'))
sys.path.insert(1,os.environ['LC_ORACLE'])
import group
import source
source.folder=root/'oracle'
suite=runpy.run_path(str(root/'oracle/run.py'))['suite']
data=lzma.decompress((root/'oracle/cases.jsonl.xz').read_bytes())
tests=suite(list(map(json.loads,data.splitlines())))
from linked import imports
os.chdir(Path(os.environ['LC_ORACLE']).parent)
code=imports()+group.join([root/f for f in (root/'join.txt').read_text().splitlines()])
with tempfile.TemporaryDirectory() as work:
    src=Path(work)/'test.lsrk'
    src.write_text(code+'\n'+tests.replace('pub fn test_lc_','@export_abi\npub fn test_lc_'))
    obj=src.with_suffix('.wasm')
    subprocess.run([group.LASER,'build',src,'--release','--lean','--target=wasm32','-o',obj],check=True,stdout=subprocess.DEVNULL)
    n=subprocess.check_output(['node',Path(os.environ['LC_ORACLE'])/'wasm.js',obj])
    assert int(n)==tests.count('pub fn test_lc_')
