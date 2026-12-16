"""Drive the two release commands with synthetic replies in private copies."""
import hashlib
import json
import os
from pathlib import Path
import sys
from check import OUT, SRC, run
from integrate import overlay
from workspace import tree

def drive(adapt):
    root=(overlay('peer-adapter') if adapt else tree('peer-stock')).resolve()
    data=root/'layout/corpus/data'
    paths=sorted([*data.rglob('development.frames'),*data.rglob('held-out.digests')])
    assert len(paths)==28 and data.resolve().is_relative_to(OUT)
    for p in paths:
        original=SRC.parent/'data'/p.relative_to(data)
        assert p.resolve().is_relative_to(OUT) and not p.samefile(original)
        assert p.read_bytes()==original.read_bytes()
    target=OUT/'peer-target'
    env={'LC_LIB':str(OUT),'RUSTFLAGS':f'-Lnative={OUT}'}
    run('cargo','build','--release','--offline','--locked','--target-dir',target,
        '-p','exact-layout-corpus','--bin','exact-layout-corpus',cwd=root,env=env)
    exe=target/'release/exact-layout-corpus'
    # The binary embeds its own manifest directory. Refuse any copy
    # without the private root before invoking the writing command.
    assert os.fsencode(root/'layout/corpus') in exe.read_bytes()
    peer=root/'bun'
    peer.write_text(f'#!{sys.executable}\n'+Path('captures/oracle/peer.py').read_text())
    peer.chmod(0o755)
    trace=root/'trace'
    trace.write_bytes(b'')
    env.update(PATH=str(root)+os.pathsep+os.environ['PATH'],LC_COPY=str(root),
               LC_TRANSCRIPT=str(trace),EXACT_CORPUS_ROTATION='31')
    drift=run(exe,'recapture',cwd=root,env=env,failure=True)
    assert b'development seed ' in drift and b'sampled captures drifted' in drift
    run(exe,'capture',cwd=root,env=env)
    files={str(p.relative_to(data)):p.read_bytes() for p in paths}
    assert sum(len(v.splitlines())-1 for v in files.values())==19000
    same=run(exe,'recapture',cwd=root,env=env)
    assert b'Recaptured 608 documents' in same
    return files,trace.read_bytes(),drift,same

def compare():
    stock=drive(False)
    alt=drive(True)
    for label,a,b in zip(['files','trace','drift','recapture'],stock,alt):
        assert a==b,label
    files,trace,drift,same=stock
    from rotation import record
    record()
    return dict(files=len(files),rows=sum(len(v.splitlines())-1 for v in files.values()),batches=len(trace.splitlines()),
                trace_sha256=hashlib.sha256(trace).hexdigest(),
                drift_sha256=hashlib.sha256(drift).hexdigest(),
                recapture=same.decode().splitlines())
