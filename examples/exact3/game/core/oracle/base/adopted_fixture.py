"""Use Saves' candidate games and Rust's actual report classification."""
from pathlib import Path
import os

cases=(Path(os.environ['GC_ROOT'])/'saves/oracle/adoption.rs').read_text()
adopt=(Path(os.environ['RUST_TREE'])/'game/core/src/save/adopt.rs').read_text()
Path('adopted_game.rs').write_text(cases[:cases.index('fn adopt<')] +
    adopt[adopt.index('fn report_has_changes'):adopt.index('fn shape_wire')])
