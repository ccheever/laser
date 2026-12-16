"""Take the exhaustive curve list from the track acceptance test."""
from pathlib import Path
import os

text = (Path(os.environ['RUST_TREE'])/'game/core/tests/track_phase.rs').read_text()
i = text.index('let curves = ') + len('let curves = ')
Path('track_def.rs').write_text(text[i:text.index(';', i)])
