"""Original dependency storage, routing, wake and unwind with a fixture World."""
from pathlib import Path
import os

game = Path(os.environ['RUST_TREE'])/'game'
read = (game/'core/src/read.rs').read_text()
store = game/'store/src'
fragment = read[read.index('pub(crate) fn tick_key'):read.index('#[cfg(test)]\n#[path = "tests/read_routes.rs"]')]
fragment += read[read.index('pub(crate) struct Recording'):]
fragment += "\nimpl Read<'_> {\n" + read[read.index('    pub fn before('):read.index('    /// The world this reads')] + '}\n'
Path('recorder.rs').write_text(fragment)
parts = []
for name, start in [('query', 'pub trait ReadObserver'), ('staging', 'pub fn contract<T>')]:
    text = (store/f'{name}.rs').read_text()
    i = text.index(start)
    parts.append(text[i:text.index('\n}', i) + 2])
Path('recording_store.rs').write_text('\n'.join(parts))
