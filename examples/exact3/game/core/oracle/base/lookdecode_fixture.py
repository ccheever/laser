"""Use the actual wire records and the counted reader from Core."""
from pathlib import Path
import os

src = (Path(os.environ['RUST_TREE'])/'game/core/src/look_rows.rs').read_text()
part = src[src.index('#[derive(Clone, Data)]\nstruct Part'):src.index('type Decode =')]
reader = src[src.index('    thread_local!'):src.index('    #[test]')]
Path('lookdecode_game.rs').write_text(part + reader)
