"""Run the ignored verifier inputs against an existing integration overlay.

Run the regular check first. Supply its work directory as argv[1].
Pass release as argv[2] for the release-only tests and readings.
"""
from pathlib import Path
import json
import os
import subprocess
import sys

from integrate import describe

work = Path(sys.argv[1]).resolve()
root = work / 'shadow'
env = dict(os.environ, EXACT_SESSION_TEST_PREBUILT='1', CARGO_NET_OFFLINE='true')
env.pop('EXACT_VERIFY_TEST_BINARY',None)
env.pop('EXACT_SESSION_BINARY',None)
assert (root/'session/verify/vfy/libvfy.a').is_file()
mode = sys.argv[2]
assert mode in ('debug','release')
if mode == 'release':
    env['EXACT_SESSION_BINARY'] = str(Path(env['CARGO_TARGET_DIR']).resolve()/'release/exact')
    build = ['cargo','build','--offline','--locked','--release','-p','exact-cli','--bin','exact']
    selection = ['--release','--test','readings','--test','release']
else:
    build = ['cargo','build','--offline','--locked','-p','exact-cli','--bins']
    selection = ['--lib','--test','cli','--test','device','--test','verify']
subprocess.run(build,cwd=root,env=env,check=True)
cmd = ['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-session-verify',
       *selection,'--','--ignored','--test-threads=1']
log=work/('hourly-'+mode+'.log')
with log.open('w') as stream:
    code=subprocess.call(cmd,cwd=root,env=env,stdout=stream,stderr=subprocess.STDOUT)
print(json.dumps({' '.join(cmd):describe(log,code)},indent=2))
sys.exit(code)
