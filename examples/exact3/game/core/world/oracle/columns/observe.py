"""Log the real schema and the answer Rust computed before Store::stage."""
from pathlib import Path
import sys

src = Path(sys.argv[1])/'game/core/src/staged.rs'
source = src.read_text()
needle = '        let slot = found.ok_or(Unstaged::Column(id))?;'
assert source.count(needle) == 1
src.write_text(source.replace(needle, '''        if let Some(path) = std::env::var_os("GC_STAGE_LOG") {
            use std::io::Write;
            let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
            write!(file, "{id} {} {}", found.map_or(u32::MAX, |i| i as u32), schema.saved.len()).unwrap();
            for &i in &schema.saved {
                let col = schema.columns[i];
                write!(file, " {} {} {}", col.id, i, (col.writer == crate::registry::By::Game) as u8).unwrap();
            }
            writeln!(file).unwrap();
        }
''' + needle))
