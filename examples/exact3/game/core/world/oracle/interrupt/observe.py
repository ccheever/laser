"""Capture dense watches and panic checkpoints without changing the checks."""
from pathlib import Path
import os
import shutil

tests = Path(os.environ['RUST_TREE']) / 'game/core/tests'
source = (tests/'dense.rs').read_text()
for marker, observe in [
    ('let (rows, runs) = (strip(&a, &ia), strip(&b, &ib));', '''
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new().append(true).create(true).open("watch.txt").unwrap();
    writeln!(f, "{} {} {} {} {} {}", LAST.n, fault.is_some() as u32, entity.index,
        entity.generation, rows.len(), runs.len()).unwrap();
    for change in rows.iter().chain(&runs) {
        writeln!(f, "{} {:?} {} {}", change.0.0, change.1,
            change.2.as_ref().unwrap(), change.3.as_ref().unwrap()).unwrap();
    }'''),
    ('let opened = checkpoint.open();', '''
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new().append(true).create(true).open("panic.txt").unwrap();
    writeln!(f, "{} {} {} {} {} {}", layout.n, dense as u32, sim.tick().0, hash, opened.hash(), why).unwrap();'''),
]:
    assert source.count(marker) == 1
    source = source.replace(marker, marker + observe)
start = source.index('fn watched(')
end = source.index('#[test]', start)
watch = source[start:end].replace('fn watched(', 'fn small_watched(').replace('nth(100)', 'nth(3)')
start = source.index('fn after_panic(')
end = source.index('#[test]', start)
panic = source[start:end].replace('fn after_panic(', 'fn small_panic(')
small = (watch + panic).replace('LAST', 'Layout::of(12, true, true)')
Path('dense.rs').write_text(source + small + '''
#[test]
fn small_loops() {
    small_watched(None).unwrap();
    assert!(small_watched(Some(Fault::DenseUnwatched)).unwrap_err().contains("by runs []"));
    assert_eq!(small_panic(false).unwrap(), small_panic(true).unwrap());
}
''')
shutil.copytree(tests/'dense', 'dense')
