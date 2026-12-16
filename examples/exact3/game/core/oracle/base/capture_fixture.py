"""Run the pinned capture, restore and slot replacement methods on Rc<u64>."""
from pathlib import Path
import os

src = (Path(os.environ['RUST_TREE'])/'game/core/src/resources.rs').read_text()
capture = src[src.index('pub(crate) struct ResourceCapture'):src.index('#[derive(Default)]\nstruct Slot')]
slot = src[src.index('struct Slot {'):src.index('    paged_hash:')] + '}\n'
replace = src[src.index('impl Slot {'):src.index("/// A world's resources")]
methods = src[src.index('    pub fn capture('):src.index('    /// Appends the resource')]
Path('capture_def.rs').write_text(capture + slot + replace + 'impl Resources {\n' + methods + '}\n')
