"""Run the ignored verifier inputs against an existing integration overlay.

Run the regular check first. Supply its work directory as argv[1].
Pass release as argv[2] for the release-only tests and readings.
"""
from pathlib import Path
import hashlib
import json
import os
import subprocess
import shutil
import sys

from integrate import describe

work = Path(sys.argv[1]).resolve()
root = work / 'shadow'
env = dict(os.environ, EXACT_SESSION_TEST_PREBUILT='1', CARGO_NET_OFFLINE='true')
env.pop('EXACT_VERIFY_TEST_BINARY',None)
env.pop('EXACT_SESSION_BINARY',None)
identity = json.loads((work/'build.json').read_text())
assert identity['compiler']==env['K_PIN'] and identity['rust_pin']==env['EXACT3_PIN']
assert identity['native_sha256']==hashlib.sha256((root/'session/verify/vfy/libvfy.a').read_bytes()).hexdigest()
mode = sys.argv[2]
assert mode in ('debug','release')
if mode == 'release':
    env['EXACT_SESSION_BINARY'] = str(Path(env['CARGO_TARGET_DIR']).resolve()/'release/exact')
    build = ['cargo','build','--offline','--locked','--release','-p','exact-cli','--bin','exact']
    selection = ['--release','--test','readings','--test','release']
else:
    build = ['cargo','build','--offline','--locked','-p','exact-cli','--bins']
    selection = ['--lib','--test','cli','--test','device','--test','verify']
subprocess.run(build,cwd=root,env=env,check=True,stdout=sys.stderr)
cmd = ['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-session-verify',
       *selection,'--','--ignored','--test-threads=1']
log=work/('hourly-'+mode+'.log')
with log.open('w') as stream:
    code=subprocess.call(cmd,cwd=root,env=env,stdout=stream,stderr=subprocess.STDOUT)
result={' '.join(cmd):describe(log,code)}
if mode=='release':
    # Additional invocation after the untouched release suite. Never
    # count it among the pinned suite's tests.
    dest=root/'session/verify/tests/continuation.rs'
    assert not dest.exists()
    shutil.copyfile('oracle/continuation.rs',dest)
    try:
        follow=['cargo','test','--offline','--locked','-p','exact-session-verify',
                '--release','--test','continuation']
        log=work/'continuation.log'
        with log.open('w') as stream:
            supplemental=subprocess.call(follow,cwd=root,env=env,stdout=stream,stderr=subprocess.STDOUT)
        result['supplemental '+' '.join(follow)]=describe(log,supplemental)
        code=code or supplemental
    finally:
        dest.unlink()
record=dict(**identity, build=' '.join(build), tests=result)
(work/('hourly-'+mode+'.json')).write_text(json.dumps(record,indent=2)+'\n')
print(json.dumps(result,indent=2))
sys.exit(code)
