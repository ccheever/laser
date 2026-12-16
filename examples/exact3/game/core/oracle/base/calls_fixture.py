"""Use the four original, unchanged game implementations."""
from pathlib import Path
import os

core = Path(os.environ["RUST_TREE"]) / "game/core"


def section(name, start, end):
    s = (core/name).read_text()
    first = s.index(start)
    return s[first:s.index(end, first)]


field = section('tests/present_cost.rs', 'use exact_game_core::*;', '#[cfg(debug_assertions)]')
empty = section('examples/physics_baseline.rs', 'use exact_game_core::', '#[no_mangle]')
ordinary = section('tests/content.rs', 'use exact_game_core::data::', 'struct NoContentSetup;')
scratch = section('tests/scratch.rs', 'use exact_game_core::*;', '#[cfg(debug_assertions)]')
for name, text in [('field', field), ('scene', empty), ('ordinary', ordinary), ('scratch', scratch)]:
    Path(name+'.rs').write_text(text)
