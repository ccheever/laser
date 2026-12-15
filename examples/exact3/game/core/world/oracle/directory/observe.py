"""Log actual slot bindings, paged operation ordinals and store lookups."""
from pathlib import Path
import sys

src = Path(sys.argv[1])/'game/core/src/resources.rs'
s = src.read_text()
for old, new in [
    ('            .map(|(i, entry)| Slot {', '''            .map(|(i, entry)| {
                let mut callback = u32::MAX;
                let slot = Slot {'''),
    ('                    .map(|(_, hash, ..)| *hash),', '''                    .map(|row| {
                        callback = schema.registration.paged.iter()
                            .position(|p| std::ptr::eq(p, row)).unwrap() as u32;
                        row.1
                    }),'''),
    ('                ..Slot::default()\n            })', '''                ..Slot::default()
                };
                if let Some(mut f) = directory_trace() {
                    use std::io::Write;
                    let paged = &schema.registration.paged;
                    write!(f, "1 {i} {} {} {} {} {callback}", entry.id, schema.content.len(),
                        paged.len(), slot.content as u8).unwrap();
                    for index in &schema.content { write!(f, " {index}").unwrap(); }
                    for row in paged { write!(f, " {}", row.0).unwrap(); }
                    writeln!(f).unwrap();
                }
                slot
            })'''),
    ('        exact_game_store::listed_slot(', '        let found = exact_game_store::listed_slot('),
    ('            exact_game_data::shown(type_name::<R>()),\n        )', '''            exact_game_data::shown(type_name::<R>()),
        );
        if let Some(mut f) = directory_trace() {
            use std::io::Write;
            write!(f, "2 {} {} {} 0 {found} 0", R::LIST.0, R::INDEX, self.bases.len()*2).unwrap();
            for (list, base) in &self.bases { write!(f, " {} {base}", list.0).unwrap(); }
            writeln!(f).unwrap();
        }
        found'''),
]:
    assert s.count(old) == 1, old
    s = s.replace(old, new)
src.write_text(s + '''
fn directory_trace() -> Option<std::fs::File> {
    std::env::var_os("GC_DIRECTORY_LOG").map(|path|
        std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap())
}
''')
