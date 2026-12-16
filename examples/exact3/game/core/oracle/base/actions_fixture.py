"""Extract the pinned Input implementation with its private storage and readers."""
from pathlib import Path
import os

core = Path(os.environ['RUST_TREE'])/'game/core/src'
src = (core/'input.rs').read_text()
def part(start, end):
    i = src.index(start)
    return src[i:src.index(end,i)]

Path('input_fixture.rs').write_text(
    part('/// What one player holds', 'impl Pending {') +
    '#[path = "'+str(core/'input/contacts.rs')+'"]\nmod contacts;\nuse contacts::Anchors;\n' +
    part('#[derive(Clone, Default)]\npub struct Input', 'impl std::fmt::Debug for Input') +
    part('macro_rules! visits', '    pub(crate) fn hash_moves(') +
    part('    fn held(&mut self, player:', '    /// The player\'s pointer events') + '}\n')
