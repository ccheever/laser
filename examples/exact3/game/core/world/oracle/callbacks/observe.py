"""Instrument copies of the original tests. All assertions and game bodies still run."""
from pathlib import Path
import os

here = Path(__file__).parent
fixtures = Path(os.environ['RUST_TREE']) / 'game/core/tests'


def observe(file, changes):
    text = (fixtures / file).read_text()
    for before, after in changes:
        assert text.count(before) == 1, before
        text = text.replace(before, after)
    return text


cost = observe('scratch.rs', [
    ('            sim.step(8);', '''            sim.step(8);
            record(0, size, seed as u32, 8, sim.counters().scratch_clears());'''),
    ('|_, v| v.0.resize(*n as usize, 0)', '''|_, v| {
                    let before = v.0.len();
                    v.0.resize(*n as usize, 0);
                    record(1, *n, before as u32, v.0.len() as u32, v.0.iter().sum());
                }''')
])
panic = observe('scratch_boundaries.rs', [
    ('|_, b| b.0.push(1)', '''|_, b| {
            let before = b.0.len();
            b.0.push(1);
            if std::thread::current().name().unwrap().contains("caught_callback_and_clear_panics") {
                record(6, before as u32, b.0.len() as u32, 0, *b.0.last().unwrap());
            }
        }'''),
    ('        s.step(1);\n    }\n}', '''        let before = s.counters().scratch_clears();
        s.step(1);
        record(7, 0, 0, 0, s.counters().scratch_clears() - before);
    }
}'''),
    ('        self.values.clear();', '''        record(2, self.panic_clear as u32, self.values.len() as u32, 0, 0);
        self.values.clear();'''),
    ('        let mut s = start();\n        s.edit', '''        let mut s = start();
        record(3, in_clear as u32, 0, 0, 0);
        s.edit'''),
    ('            w.with_scratch::<Panics, _>(|_, p| assert!(p.values.is_empty()));',
     '''            record(4, match text { "clear seed" => 1, "callback seed" => 2, _ => 3 }, 0, 0, 0);
            w.with_scratch::<Panics, _>(|_, p| {
                assert!(p.values.is_empty());
                record(5, p.panic_clear as u32, p.values.len() as u32, 0, 0);
            });'''),
])
Path('callbacks.rs').write_text((here/'record.rs').read_text() + '\nmod cost { use super::record;\n' +
                                cost + (here/'seed.rs').read_text() +
                                '\n}\nmod panic_case { use super::record;\n' + panic + '\n}\n')
