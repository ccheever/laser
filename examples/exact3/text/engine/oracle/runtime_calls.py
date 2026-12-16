"""Witness native calls after the status check, only in test builds."""
import re
import shutil
from assemble import here, scratch


def instrument():
    events = scratch / "called"
    if events.exists():
        shutil.rmtree(events)
    events.mkdir()
    binding = scratch / "native/engine.rs"
    text = binding.read_text()
    def insert(m):
        name = m[2]
        trace = ""
        if name == "te_inline_update":
            trace = '\n    if out_ret == -2 { println!("TE_INLINE_GROW"); }\n'
        return m[1]+trace+"""
    static FIRST: std::sync::Once = std::sync::Once::new();
    FIRST.call_once(|| std::fs::write(concat!(env!("TMPDIR"),"/called/"""+name+""""), b"").unwrap());
"""
    result,n = re.subn(r'(?ms)(^pub fn (te_\w+)\([^\n]+\{\n(?:(?!^\}).)*?LaserError::from_status\(st\)\?;)',insert,text)
    assert n>0
    binding.write_text(result)


def verify(expected, observed):
    missing = expected-observed
    if missing:
        raise RuntimeError("missing native K return: "+", ".join(sorted(missing)))


def audit(groups):
    expected = set()
    for group in groups:
        path = here/group/"oracle/native.txt"
        if path.is_file():
            expected.update(path.read_text().split())
        if group == "itemize":
            expected.update((here/group/"oracle/supplement.txt").read_text().split())
    observed = {p.name for p in (scratch/"called").iterdir()}
    assert expected
    verify(expected,observed)
    # Replay the same successful Rust results while removing every return
    # from one entry at a time. A stock fallback would have this trace.
    refused = []
    for name in sorted(expected):
        try:
            verify(expected,observed-{name})
        except RuntimeError:
            refused.append(name)
    assert len(refused)==len(expected)
    return dict(successful=sorted(observed),missing_return_refused=refused)


def extra(run,stock,staged,only_engine):
    import os
    import json
    import hashlib
    from integrate import flags_for
    traces=[]
    for root in [stock,staged]:
        lib=root/"text/engine/src/lib.rs"
        linebreak = root / "text/engine/src/linebreak.rs"
        body = linebreak.read_bytes()
        original=lib.read_bytes()
        try:
            linebreak.write_bytes(body + (here / "oracle/token_probe.rs").read_bytes())
            lib.write_bytes(original+(here/"oracle/call_probe.rs").read_bytes())
            env=dict(os.environ,**(flags_for(only_engine) if root==staged else {}))
            log=run("cargo","test","--locked","--offline","-p","exact-text","--lib",
                    "te_witness_native","--","--nocapture",cwd=root,env=env)
            match,=re.findall(r"TE_NATIVE (\[[^\n]+\])",log)
            assert "test linebreak::te_witness_native_tokens ... ok" in log
            assert "test te_witness_native_parts ... ok" in log
            traces.append(match)
            if root == staged:
                growth = log.count("TE_INLINE_GROW")
                # The integrated collector now owns its stack in TeItemsOwner.
                # The former Rust scratch buffer must never be extended.
                assert growth == 0, growth
        finally:
            lib.write_bytes(original)
            linebreak.write_bytes(body)
    assert traces[0]==traces[1]
    out = dict(values=len(json.loads(traces[0])),inline_extensions=growth,sha256=hashlib.sha256(traces[0].encode()).hexdigest())
    if not only_engine:
        # The original suites do not exercise every public itemize path.
        import runpy
        supplement = runpy.run_path(str(here/"itemize/oracle/faults.py"))
        from run import commands
        out["itemize"] = supplement["check"](run, commands, staged, flags_for(False))
    return out
