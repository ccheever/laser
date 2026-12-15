"""Insert frame observations without changing the dense fixture's checks."""
from pathlib import Path
import os
import shutil

tests = Path(os.environ['RUST_TREE']) / 'game/core/tests'
here = Path(__file__).parent
source = (tests/'dense.rs').read_text()
for marker, observe in [
    ('let (got, want) = (poses(&sim), poses(&walked));',
     '\n        record_poses(&sim, tick, &got);'),
    ('let (c, n) = (sim.counters(), pages as u64 * 512);',
     '''
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().append(true).create(true).open("cost.txt").unwrap();
        writeln!(f, "{} {} {} {} {} {} {} {}", pages, fault.is_some() as u32,
            c.rows_marked(), c.rows_propagated(), c.pages_prepared(), c.pages_copied(),
            c.derived_bytes_written(), c.derived_presence_writes()).unwrap();'''),
]:
    assert source.count(marker) == 1
    source = source.replace(marker, marker + observe)
Path('dense.rs').write_text(source + (here/'observe.rs').read_text())
shutil.copytree(tests/'dense', 'dense')
