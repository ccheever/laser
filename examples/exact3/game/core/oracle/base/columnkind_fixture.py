"""Use the four original Core lists, including their components! constructors."""
import os
from pathlib import Path
tests=Path(os.environ['RUST_TREE'])/'game/core/tests'
for stem,source,start,end in [
    ('fighter','data','use exact_game_core::data', 'fn fighter()'),
    ('dense','dense/twins', 'use exact_game_core::math', 'pub struct Twins<'),
    ('cache','scratch_boundaries','use exact_game_core::*;', 'struct Example;'),
    ('owning','miri','/// What the two caches', 'pub struct Owning;'),
]:
    text=(tests/(source+'.rs')).read_text()
    part=text[text.index(start):text.index(end)]
    if stem=='owning':
        part='use exact_game_core::*; use std::mem::ManuallyDrop;\n'+part
    Path(stem+'_kind.rs').write_text(part)
