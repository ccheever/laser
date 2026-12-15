"""Observe the real exchange, first dereference, and mark predicate."""
from pathlib import Path
import sys

src = Path(sys.argv[1])/'game/core/src/resources.rs'
source = src.read_text()
for old, new in [
    ('        let held = self.value.replace(value).filter(|_| !first);', '''        let before = self.mark.get();
        let memo = self.hash.get();
        let occupied = self.value.borrow().is_some();
        let held = self.value.replace(value).filter(|_| {
            if first {
                write_event(1, [before, memo.is_some() as u64, memo.unwrap_or_default(),
                    revision.0, first as u64, occupied as u64, 1, self.mark.get(),
                    self.hash.get().is_some() as u64, self.hash.get().unwrap_or_default()]);
            }
            !first
        });'''),
    ('        held\n    }', '''        write_event(1, [before, memo.is_some() as u64, memo.unwrap_or_default(),
            revision.0, first as u64, (occupied && !first) as u64, 0, self.mark.get(),
            self.hash.get().is_some() as u64, self.hash.get().unwrap_or_default()]);
        held
    }'''),
    ('        if !self.written {', '''        let written = self.written;
        let memo = self.slot.hash.get();
        let strong = Rc::strong_count(value);
        let weak = Rc::weak_count(value);
        let before = Rc::as_ptr(value);
        let old = self.slot.mark.get();
        let store_before = self.store.revision().0;
        if !self.written {'''),
    ('        let value = Rc::get_mut(value).expect("made this world\'s own above");', '''        write_event(2, [written as u64, strong as u64, weak as u64, if written { old } else { store_before },
            memo.is_some() as u64, memo.unwrap_or_default(),
            (!std::ptr::addr_eq(before, Rc::as_ptr(value))) as u64, self.slot.mark.get(),
            self.slot.hash.get().is_some() as u64, self.slot.hash.get().unwrap_or_default()]);
        let value = Rc::get_mut(value).expect("made this world's own above");'''),
    ('        self.slots[slot].mark.get() > since.0', '''        let mark = self.slots[slot].mark.get();
        let answer = self.slots[slot].mark.get() > since.0;
        write_event(3, [mark, since.0, answer as u64, 0, 0, 0, 0, 0, 0, 0]);
        answer'''),
]:
    assert source.count(old) == 1, old
    source = source.replace(old, new)
src.write_text(source + '''
fn write_event(kind: u64, row: [u64; 10]) {
    if let Some(path) = std::env::var_os("GC_WRITE_LOG") {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        write!(f, "{kind}").unwrap();
        for word in row { write!(f, " {word}").unwrap(); }
        writeln!(f).unwrap();
    }
}
''')
