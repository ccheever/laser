"""Use the original Buffer, as_any method and typed downcast."""
from pathlib import Path
import os
s=(Path(os.environ['RUST_TREE'])/'game/core/src/looks.rs').read_text()
Path('original.rs').write_text(s[s.index('pub(crate) trait LookValue'):s.index('impl Clone for Box<dyn LookValue>')])
