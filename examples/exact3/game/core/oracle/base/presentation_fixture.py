"""Use the original Field and resize Scene in the comparison executable."""
import os
from pathlib import Path
src=Path(os.environ['RUST_TREE'])/'game/core/tests'
field=(src/'present_cost.rs').read_text()
a=field.index('use exact_game_core::*;')
Path('field.rs').write_text(field[a:field.index('#[cfg(debug_assertions)]', a)])
resize=(src/'view_resize.rs').read_text()
Path('resize.rs').write_text(resize[:resize.index('fn check(')])
