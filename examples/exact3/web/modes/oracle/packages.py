"""Run Cargo unchanged under an offline test runner."""
from integrate import work,tree,env
import platform,subprocess,sys,pathlib,shlex

def run_package(package):
    args=['cargo','test','--offline','--locked','--no-fail-fast','-p',package]
    log=work/(package+'.log')
    print(shlex.join(args),flush=True)
    with log.open('w') as stream:
        rc=subprocess.run(args,cwd=tree,stdout=stream,stderr=subprocess.STDOUT,
            env=dict(env,CARGO_PROFILE_TEST_DEBUG='0',RUST_TEST_THREADS='2',CARGO_NET_OFFLINE='true',
                     CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER=str(work/'offline'),CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER=str(work/'offline'))).returncode
    print(package,rc,log.read_text()[-380:],flush=True)
    return rc

def prepare():
    # Use a single executable name. Cargo's runner setting splits on spaces.
    path=work/'offline'
    path.write_text('#!/bin/sh\nif [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi\nexec '+shlex.join(
        ['sandbox-exec','-p','(version 1) (allow default) (deny network*)'] if platform.system()=='Darwin' else
        [sys.executable,'-B',str(pathlib.Path('oracle/offline.py').resolve())])+' "$@"\n')
    path.chmod(0o755)

if __name__=='__main__':
    prepare()
    for package in ['exact-web-routes-check','exact-static-web']:
        run_package(package)
