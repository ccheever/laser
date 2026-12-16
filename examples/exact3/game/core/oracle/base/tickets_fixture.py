"""Compile the original private index with its actual Store work counters."""
from pathlib import Path
import os

src = Path(os.environ['RUST_TREE'])/'game/core/src/paged_index.rs'
Path('tickets_def.rs').write_bytes(src.read_bytes())
artifacts=[lib for line in Path('libs').read_text().splitlines() if line.startswith('-Ldependency=')
           for lib in Path(line.split('=',1)[1]).glob('libexact_game_store-*.rlib')]
assert len(artifacts)==1,artifacts
Path('tickets-store').write_text(str(artifacts[0]))
