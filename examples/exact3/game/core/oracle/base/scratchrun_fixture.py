"""Use the two complete scratch games from Core's own proof tests."""
from pathlib import Path
import os

source=(Path(os.environ['RUST_TREE'])/'game/core/tests/scratch.rs').read_text()
start=source.index('    #[derive(Clone, Copy)]\n    struct Delayed')
end=source.index('    #[test]', start)
Path('scratchrun_game.rs').write_text(source[:source.index('#[cfg(debug_assertions)]\nstruct CostGame')]+source[start:end])
