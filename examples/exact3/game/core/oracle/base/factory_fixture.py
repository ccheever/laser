"""Compile the original Tally and both Counter registrations in separate modules."""
from pathlib import Path
import os
tests=Path(os.environ['RUST_TREE'])/'game/core/tests'
src=(tests/'poison.rs').read_text()
Path('factory_tally.rs').write_text(src[src.index('use exact_game_core::*;'):src.index('fn said(')])
src=(tests/'save_loading.rs').read_text()
Path('factory_counter.rs').write_text(src[:src.index('fn made()')])
src=(tests/'boundary.rs').read_text()
Path('factory_stateless.rs').write_text(src[src.index('use exact_game_core::data'):src.index('struct Hooked;')])
src=(tests/'games/mod.rs').read_text()
Path('factory_double.rs').write_text(src[src.index('#[derive(Default)]'):src.index('/// The fixture with the double registered')])
