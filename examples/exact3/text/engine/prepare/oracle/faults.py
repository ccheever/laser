"""Exercise API paths absent from Cargo's default test set on both builds."""
import hashlib
import os
from pathlib import Path

folder = Path(__file__).parent


def check(run, commands, staged, flags):
    scratch = staged.parent
    digests = {}
    for root in (scratch/'stock', staged):
        path = root/'text/engine/src/lines/prepared.rs'
        source = path.read_bytes()
        try:
            with path.open('a') as f:
                f.write("""
#[cfg(test)]
#[test]
fn te_prepare_trace() {
    let mut data = Vec::<u8>::new();
    let mut emit = |values: &[u32]| {
        for &v in values {data.extend(v.to_le_bytes())}
    };
""")
                f.write((folder/'views.rs').read_text())
                f.write('std::fs::write("trace.bin", data).unwrap();\n}\n')
            log = run('cargo','test','--locked','--offline','-p','exact-text','--lib','te_prepare_trace',
                      cwd=root,env=dict(os.environ,**(flags if root==staged else {})))
            assert 'test result: ok. 1 passed' in log
            data = (root/'text/engine/trace.bin').read_bytes()
            assert data
            digests[root.name] = hashlib.sha256(data).hexdigest()
        finally:
            path.write_bytes(source)
    assert len(set(digests.values()))==1
    return digests
