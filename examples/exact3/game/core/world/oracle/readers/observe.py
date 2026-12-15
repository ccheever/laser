"""Log each side of the original change-set comparison before it can return."""
from pathlib import Path
import os
import shutil

tests = Path(os.environ['RUST_TREE']) / 'game/core/tests'
source = (tests/'dense.rs').read_text()
marker = 'let (rows, runs) = (seen(&mut a), seen(&mut b));'
assert source.count(marker) == 1
source = source.replace(marker, marker + '''
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new().append(true).create(true).open("readers.txt").unwrap();
            writeln!(f, "{} {} {} {} {} {}\\n{}\\n{}", layout.n, layout.holes as u32,
                layout.empty as u32, tick, fault.is_some() as u32, (rows == runs) as u32,
                rows, runs).unwrap();''')
start = source.index('fn readers(')
end = source.index('#[test]', start)
small = source[start:end].replace('fn readers(', 'fn small_read(')
small = small.replace('in LAYOUTS', 'in [Layout::of(12, true, true)]')
Path('dense.rs').write_text(source + small + '''
#[test]
fn small_readers() {
    small_read(None).unwrap();
    assert!(small_read(Some(Fault::DenseSkipLastRow)).unwrap_err().contains("by runs"));
}
''')
shutil.copytree(tests/'dense', 'dense')
