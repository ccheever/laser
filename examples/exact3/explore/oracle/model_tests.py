"""exact-model directly includes explore/src/search.rs in its test build."""
from pathlib import Path
import json,os,subprocess as sp,sys
from portable import work
target=work/'workspace'
(work/'faults.txt').unlink(missing_ok=True)
def run(*cmd):
    return sp.run(cmd,cwd=target,text=True,capture_output=True)
source=target/'explore/src/search.rs'
original=source.read_text()
bindings=work/'libk.rlib'
cmd=['rustc','--edition=2021','--crate-name','k','--crate-type=rlib','-O',work/'explore.rs','-o',bindings]
sp.run(cmd,cwd=target,check=True)
# Keep the generated unsafe FFI outside the original forbid(unsafe_code) crate.
start=original.index('#[allow(unused_imports)]')
end=original.index('include!("serve.rs");',start)
source.write_text(original[:start]+'use k;\n'+original[end:])
try:
    cmd=['cargo','rustc','--locked','--offline','--release','--tests','-p','exact-model','--message-format=json','--','--extern',f'k={bindings}','-L',f'native={work}','-lstatic=explore']
    r=run(*cmd)
    events=[json.loads(x) for x in r.stdout.splitlines() if x.startswith('{')]
    if r.returncode:
        print(r.stderr)
        for e in events:
            if e.get('reason')=='compiler-message': print(e['message']['rendered'])
        sys.exit(1)
    executables=[e['executable'] for e in events if e.get('executable')]
    assert len(executables)==1
    binary=executables[0]
    (work/'model-test-path').write_text(binary)
    # The adapter logs each K/subject dialogue; oracle/faults.py turns them
    # into the K transcripts that oracle/faults.txt must equal.
    log=work/'transcripts.txt'
    log.unlink(missing_ok=True)
    r=sp.run([binary,'--test-threads=1','--nocapture'],cwd=target,text=True,capture_output=True,
             env=dict(os.environ,EXPLORE_TRANSCRIPTS=str(log)))
    (work/'model-tests.log').write_text(r.stdout+r.stderr)
    from faults import select
    (work/'faults.txt').write_text(select(log.read_text() if log.exists() else ''))
    print(r.stdout[-900:],r.stderr[-900:])
    sys.exit(r.returncode)
finally:
    source.write_text(original)
