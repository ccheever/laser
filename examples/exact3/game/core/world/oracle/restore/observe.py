"""Record the Rust resource capture and the entire delayed-drop list per restore."""
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
src = Path(sys.argv[1])/'game/core/src/resources.rs'
source = src.read_text()
for old, new in [
    ('        ResourceCapture {\n            values:', '        let saved = ResourceCapture {\n            values:'),
    ('        }\n    }\n\n    /// Installs and marks a capture;', '''        };
        if let Some(mut file) = resource_trace() {
            use std::io::Write;
            for (slot, digest) in self.slots.iter().zip(&saved.content_hashes) {
                let hash = slot.hash.get();
                writeln!(file, "capture {} {} {} {} {}", slot.content as u8,
                    hash.is_some() as u8, hash.unwrap_or_default(),
                    digest.is_some() as u8, digest.unwrap_or_default()).unwrap();
            }
        }
        saved
    }

    /// Installs and marks a capture;'''),
    ('        let mut replaced = Vec::new();', '''        let observed = resource_trace().map(|file| {
            let before = self.slots.iter().map(|s|
                (resource_id(&s.value.borrow()), s.mark.get(), s.hash.get())).collect::<Vec<_>>();
            (file, before)
        });
        let mut replaced = Vec::new();'''),
    ('        replaced\n    }', (here/'after.rs').read_text() + '        replaced\n    }'),
]:
    assert source.count(old) == 1, old
    source = source.replace(old, new)
src.write_text(source + '''
fn resource_id(value: &Value) -> usize {
    value.as_ref().map_or(0, |a| Rc::as_ptr(a) as *const () as usize)
}

fn resource_trace() -> Option<std::fs::File> {
    std::env::var_os("GC_RESTORE_LOG").map(|path|
        std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap())
}
''')
