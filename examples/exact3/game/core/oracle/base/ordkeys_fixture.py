"""Use the test's Labelled order and the actual private Index."""
from pathlib import Path
import os

core = Path(os.environ['RUST_TREE'])/'game/core'
Path('ordkeys_def.rs').write_bytes((core/'src/paged_index.rs').read_bytes())
src = (core/'tests/paged_comparison.rs').read_text()
i = src.index('#[derive(',src.index('/// A key whose order reads'))
Path('labelled.rs').write_text(src[i:src.index('/// A key as a difference',i)])
artifacts=[lib for line in Path('libs').read_text().splitlines() if line.startswith('-Ldependency=')
           for lib in Path(line.split('=',1)[1]).glob('libexact_game_store-*.rlib')]
assert len(artifacts)==1,artifacts
Path('ordkeys-store').write_text(str(artifacts[0]))
