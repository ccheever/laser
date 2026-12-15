"""Exercise cli/src/session.rs through the actual exact binary without a device."""
import json, os, subprocess, tempfile
from pathlib import Path
from workspace import target,work

binary=target/"debug/exact"
with tempfile.TemporaryDirectory(dir=work) as tmp:
    app=Path(tmp)/'sample'
    app.mkdir()
    (app/'app.contract').write_text('component App\n  view\n    text "Ready"\n')
    (app/'app.json').write_text('{"app":{"name":"Sample","id":"org.example.sample"}}')
    # Preflight refuses local Swift before a build, device claim or installation.
    (app/'private.swift').write_text('// Refusal fixture\n')
    env=dict(os.environ,HOME=tmp)
    def call(*args):
        return subprocess.run([binary,*args,"--json"],cwd=app,env=env,
            capture_output=True,text=True,timeout=180)
    try:
        answer=call('open','ios','/')
    finally:
        close=call('close')
    print(json.dumps(dict(exit=answer.returncode,close=close.returncode,
        refused="cannot load app-owned Swift" in answer.stdout+answer.stderr,
        stderr=answer.stderr[-400:],stdout=answer.stdout[-1000:])))
