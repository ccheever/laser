"""Log ownership transitions without replacing any Rust decisions or tests."""
from pathlib import Path
import os
import shutil

here = Path(__file__).parent
root = Path('scratch-source')
shutil.copytree(Path(os.environ['RUST_TREE']), root, symlinks=True,
                ignore=shutil.ignore_patterns('.git', 'target'))
core = root / 'game/core'
path = core / 'src/scratch.rs'
text = path.read_text()


def replace(needle, source):
    global text
    assert text.count(needle) == 1, needle
    text = text.replace(needle, source)


replace('struct Scratches {', 'struct Scratches {\n    trace_id: u32,')
replace('expect("scratch epochs exhausted");', '''expect("scratch epochs exhausted");
        let epoch = self.epoch;
        self.trace(format_args!("begin {epoch}"));''')
replace('        let value = self.scratch.slots[at]', '''        let conflict = self.scratch.slots[at].value.is_none();
        let repeat = self.store.work().fault(crate::Fault::RepeatedScratchClear);
        let fresh = self.store.work().fault(crate::Fault::FreshScratch);
        self.scratch.trace(format_args!("take {} {at} {} {} {} {}",
            type_name::<S>(), repeat as u8, fresh as u8, clear as u8, conflict as u8));
        let value = self.scratch.slots[at]''')
replace('        self.world.scratch.slots[self.at].value = self.value.take();', '''
        self.world.scratch.slots[self.at].value = self.value.take();
        let at = self.at;
        let epoch = self.world.scratch.slots[at].epoch;
        let panicking = std::thread::panicking() as u8;
        self.world.scratch.trace(format_args!("give {at} {panicking} {epoch}"));''')
replace('                    return Err(ScratchMismatch {', '''
                    let used = self.world.scratch.used().join(",");
                    self.world.scratch.trace(format_args!("diff {} {kept} {loaded} {opened} {used}", tick.0));
                    return Err(ScratchMismatch {''')
replace('                        types: self.world.scratch.used(),\n                    });\n                }', '''
                        types: self.world.scratch.used(),
                    });
                }
                self.world.scratch.trace(format_args!("same {} {kept} {loaded} {opened}", tick.0));''')
path.write_text(text + '\n' + (here / 'trace.rs').read_text())
shutil.copyfile(here / 'extra.rs', core / 'tests/scratch_seed.rs')
with (core / 'Cargo.toml').open('a') as f:
    f.write('\n[[test]]\nname = "scratch_seed"\npath = "tests/scratch_seed.rs"\n')
