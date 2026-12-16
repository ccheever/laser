"""Replay source predicates on the same files the Rust tests actually read."""
import hashlib
import json
import os
from pathlib import Path
import re


def verify(c, oracle, inputs, tests, existence=()):
    rust = Path(os.environ["RUST_TREE"])/"android/hybrid"
    capture = (c.WORK/"capture.log").read_text()
    for test in tests:
        assert re.search(r"^test (?:\S+::)?" + re.escape(test) + r" \.\.\. ok$", capture, re.M), test
    files = {key: bytes([(rust/path).is_file()]) if key in existence else (rust/path).read_bytes() for key,path in inputs.items()}
    content = [c.literal(key,raw) for key,raw in files.items()]
    content.extend([ (c.ROOT/"oracle/source_cases.lsrk").read_text(),
                     (oracle/"contracts.lsrk").read_text() ])
    entry = "source_cases.lsrk"
    (c.WORK/entry).write_text("\n".join(content))
    report = json.loads(c.run([c.LASER, "test", entry, "--pilot-fuel","500000000",
                               "--native-timeout-ms","3600000","--json"]))
    assert report["ok"] and not report["entry_errors"]
    one, = report["entries"]
    assert one["status"]=="complete" and one["path"]==entry
    assert report["arms"]==["native-o3","native-asan-ubsan","pilot"]
    assert len(tests)==report["passed"]==len(one["tests"])
    assert all(t["status"]=="passed" for t in one["tests"])
    c.run([c.LASER,"build",entry,"--release","--lean","--target=wasm32","-o","cases.wasm"])
    c.run(["node",str(c.ROOT/"oracle/group.js"),"source","all"])
    return dict(cases=tests,tests=report["passed"],arms=len(report["arms"]),
                files={inputs[k]:hashlib.sha256(v).hexdigest() for k,v in files.items()})
