"""Build the interpreter-only mutation prefilter from the pinned checkout."""
import json
import os
from pathlib import Path
import subprocess

root=Path(__file__).resolve().parents[1]
repo=root.parents[4]
out=Path(os.environ['CARGO_TARGET_DIR'])/'session-pilot'
pin=os.environ['K_PIN']
subprocess.run(['git','diff','--exit-code',pin,'--','crates/laser-syntax','crates/laser-ir','crates/laser-pilot'],cwd=repo,check=True)
build=subprocess.check_output(['cargo','build','--offline','--locked','--release','--message-format=json',
                               '-p','laser-pilot','--target-dir',out],cwd=repo,text=True)
args=['rustc','--edition=2024','-O',root/'oracle/pilot.rs','-o',out/'replay']
for msg in map(json.loads,build.splitlines()):
    if msg['reason']=='compiler-artifact':
        for path in msg['filenames']:
            if path.endswith('.rlib'):
                args += ['-L','dependency='+str(Path(path).parent),'--extern',msg['target']['name']+'='+path]
subprocess.run(args,check=True)
