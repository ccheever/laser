"""Measure the same public calls twice. Probe only the disposable K build."""
from pathlib import Path

def measure(crate, cargo, native):
    lib = crate/'src/lib.rs'
    old = lib.read_bytes()
    example = crate/'examples/scaling.rs'
    probe = 'fn usage(_: &ModuleDoor) -> [u64;4] { [0;4] }'
    try:
        if native:
            with lib.open('a') as f:
                f.write("""
impl ModuleDoor {
    pub fn audit_usage(&self) -> [u64;4] {
        [0,1,2,3].map(|i| self.session.call(133, &[i]))
    }
}
""")
            probe = 'fn usage(d: &ModuleDoor) -> [u64;4] { d.audit_usage() }'
        example.write_text(Path('oracle/scaling.rs').read_text()+'\n'+probe+'\n')
        out = cargo('run','--release','--example','scaling')
    finally:
        if native:
            lib.write_bytes(old)
        example.unlink(missing_ok=True)
    records = [list(map(int,line.split())) for line in out.splitlines()]
    assert [r[0] for r in records]==[200,800,1600],records
    if native:
        assert all(r[3]>0 and r[4]==0 and r[5]>0 and r[3:]==records[0][3:] for r in records),records
    return records
