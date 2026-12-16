"""Run the original ignored rotation test with private, synthetic captures."""
import hashlib
import json
import os
from pathlib import Path
import re
from check import OUT, SRC, run

CASE='captures::tests::browser_recaptures_the_rotation_sample'

def rotation():
    # Reuse the exact release test binary that just ran the six offline
    # cases. Its manifest points at the private overlaid workspace.
    root=(OUT/'captures-adapter').resolve()
    peer=(OUT/'peer-adapter').resolve()
    assert root.is_relative_to(OUT) and peer.is_relative_to(OUT)
    log=(OUT/'adapter.log').read_text()
    path,=re.findall(r'Running unittests src/main.rs \(([^\n]+)\)',log)
    exe=Path(path).resolve()
    assert exe.is_relative_to(OUT/'adapter-target')
    corpus=root/'layout/corpus'
    assert os.fsencode(corpus) in exe.read_bytes()
    assert (corpus/'src/captures_tests.rs').read_bytes()==(SRC/'captures_tests.rs').read_bytes()
    assert (peer/'bun').read_bytes().endswith(Path('captures/oracle/peer.py').read_bytes())
    # The reference's data and embedded fixtures are never write targets.
    files={}
    for name in ('development.frames','held-out.digests'):
        for dst in (corpus/'data').rglob(name):
            ref=SRC.parent/dst.relative_to(corpus)
            assert dst.resolve().is_relative_to(root) and not dst.samefile(ref)
            files[dst]=dst.read_bytes()
            assert files[dst]==ref.read_bytes()
    assert len(files)==28
    trace=root/'rotation-trace'
    trace.write_bytes(b'')
    env=dict(PATH=str(peer)+os.pathsep+os.environ['PATH'],LC_COPY=str(root),
             LC_TRANSCRIPT=str(trace),EXACT_CORPUS_ROTATION='31')
    try:
        for dst in files:
            dst.write_bytes((peer/dst.relative_to(root)).read_bytes())
        result=run(exe,CASE,'--ignored','--exact',cwd=root,env=env)
        assert b'1 passed; 0 failed' in result and (CASE+' ... ok').encode() in result
    finally:
        for dst,original in files.items():
            dst.write_bytes(original)
    data=trace.read_bytes()
    calls=data.splitlines()
    measured=sum(len(json.loads(line.split(b' ',1)[1])['documents']) for line in calls)
    assert measured==608 and (OUT/'peer-stock/trace').read_bytes().endswith(data)
    return dict(case=CASE,peer='synthetic',adapter=True,rotation=31,batches=len(calls),
                documents=measured,trace_sha256=hashlib.sha256(data).hexdigest())

def record():
    from check import COMMANDS
    result=rotation()
    result['command']=COMMANDS[-1]
    result['tests_sha256']=hashlib.sha256((SRC/'captures_tests.rs').read_bytes()).hexdigest()
    result['source_sha256']=hashlib.sha256((OUT/'captures.lsrk').read_bytes()).hexdigest()
    Path('captures/oracle/rotation.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result,flush=True)

if __name__=='__main__':
    record()
