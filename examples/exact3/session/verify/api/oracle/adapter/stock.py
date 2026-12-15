"""Reproduce every failing dependent case against an untouched API."""
from pathlib import Path
import os,subprocess,shutil

lane=Path(os.environ['LANE_ROOT'])
d=Path.cwd()
root=d/'stock'
if not root.exists():
    shutil.copytree(lane/'rust',root,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
env=dict(os.environ,CARGO_TARGET_DIR=str(d/'adapter-target'),CARGO_NET_OFFLINE='true',
         CARGO_PROFILE_TEST_DEBUG='0',EXACT_SESSION_TEST_PREBUILT='1',RUST_TEST_THREADS='3')
failures=[line.split()[1] for line in (d/'integration.log').read_text().splitlines()
          if line.startswith('test ') and line.endswith(' ... FAILED')]
assert failures
for args in [['build','--profile','test','-p','exact-cli','--bins'],
             ['test','--no-fail-fast','-p','exact-session-verify','--',*failures]]:
    cmd=['cargo','--locked','--offline',*args]
    print(' '.join(cmd),flush=True)
    result=subprocess.run(cmd,cwd=root,env=env)
    if result.returncode:raise SystemExit(result.returncode)
