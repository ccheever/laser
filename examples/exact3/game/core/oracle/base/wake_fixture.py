"""Extract the installed callback and tick key, with the original ordered user map."""
from pathlib import Path
import os

src = Path(os.environ['RUST_TREE'])/'game/core/src'
scopes = (src/'present/scopes.rs').read_text()
i = scopes.index('pub(crate) fn wake_due(')
Path('wake_due.rs').write_text(scopes[i:scopes.index('\n}',i)+2]+'\n')
read = (src/'read.rs').read_text()
Path('dependency.rs').write_text(read[read.index('pub(crate) fn tick_key('):read.index('impl Dependency {')])
artifacts=[lib for line in Path('libs').read_text().splitlines() if line.startswith('-Ldependency=')
           for lib in Path(line.split('=',1)[1]).glob('libexact_game_store-*.rlib')]
assert len(artifacts)==1,artifacts
Path('wake-store').write_text(str(artifacts[0]))
