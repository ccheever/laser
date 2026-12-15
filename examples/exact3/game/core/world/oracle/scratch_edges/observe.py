"""Log the values inside the original Scratch callbacks and both unwinds."""
import os
from pathlib import Path

src = (Path(os.environ['RUST_TREE'])/'game/core/tests/scratch_boundaries.rs').read_text()
for before, after in [
    ('for boundary in 0..3 {', 'for boundary in 0..3 { trace(0, boundary, 0);'),
    ('b.0.push(1)', '{ trace(1, b.0.len(), 1); b.0.push(1) }'),
    ('b.0.push(2);', 'trace(2, b.0.len(), 2); b.0.push(2);'),
    ('b.0.push(3);', 'trace(3, b.0.len(), 3); b.0.push(3);'),
    ('w.insert(e, Cache(0));', 'w.insert(e, Cache(0)); trace(4, e.index as usize, w.require::<Cache>(e).0);'),
    ('assert_eq!(s.world().resource::<Total>().0, 0);',
     'trace(5, 0, s.world().resource::<Total>().0); assert_eq!(s.world().resource::<Total>().0, 0);'),
    ('worlds.push(s.save());', 'worlds.push(s.save()); std::fs::write(format!("edge-{boundary}"), worlds.last().unwrap()).unwrap();'),
    ('fn escaping_scratch_panic_poisons_the_simulation() {', 'fn escaping_scratch_panic_poisons_the_simulation() { trace(0, 3, 0);'),
    ('|_, _| panic!("escaping seed")', '|_, b| { trace(6, b.0.len(), 0); panic!("escaping seed") }'),
    ('assert!(catch_unwind(AssertUnwindSafe(|| s.step(1))).is_err());',
     'let next = catch_unwind(AssertUnwindSafe(|| s.step(1))); trace(7, 0, u64::from(next.is_err())); assert!(next.is_err());'),
]:
    assert src.count(before) == 1, before
    src = src.replace(before, after)
src += '''
fn trace(op: u32, at: usize, value: u64) {
    use std::io::Write;
    let mut trace = std::fs::OpenOptions::new().append(true).create(true).open("edges.txt").unwrap();
    writeln!(trace, "{op} {at} {value}").unwrap();
}
'''
Path('scratch_edges.rs').write_text(src)
