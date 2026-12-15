"""Log the save and the three Sim hashes inside the original control."""
from pathlib import Path
import os

src = (Path(os.environ['RUST_TREE'])/'game/core/tests/scratch.rs').read_text()
for line, extra in [
    ('let bytes = a.save();', 'std::fs::write("scratch.save", &bytes).unwrap();'),
    ('loaded.step(1);', 'observe(&a, &b, &loaded);'),
    ('a.step(8);', 'observe(&a, &b, &loaded);'),
]:
    assert src.count(line) == 1
    src = src.replace(line, line + '\n        ' + extra)
src += '''
fn observe(a: &Sim, b: &Sim, loaded: &Sim) {
    use std::io::Write;
    let mut trace = std::fs::OpenOptions::new().append(true).create(true).open("hashes.txt").unwrap();
    writeln!(trace, "{} {} {} {}", a.tick().0, a.hash(), b.hash(), loaded.hash()).unwrap();
}
'''
Path('scratch_restore.rs').write_text(src)
