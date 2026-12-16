"""Use the computed, supplied and wrong-argument games in the lifecycle test."""
from pathlib import Path
import os

src = (Path(os.environ['RUST_TREE'])/'game/core/tests/content_initialisers.rs').read_text()
Path('loadcontent_games.rs').write_text(src[:src.index('macro_rules! refused')] +
    src[src.index('struct Computed<const'):src.index('#[test]\nfn computed_makers_use')] +
    src[src.index('struct WrongArgs;'):src.index('#[test]\nfn a_maker_of_another_argument_type')])
