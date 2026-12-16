"""Use the original look buffers and proof storage comparison."""
from pathlib import Path
import os,sys
src=Path(os.environ['RUST_TREE'])/'game/core/src'
looks=(src/'looks.rs').read_text()
test=(src/'tests/look_proof.rs').read_text()
buffer=looks[looks.index('pub(crate) trait LookValue'):looks.index('pub(crate) type Declaration')]
row=looks[looks.index('pub(crate) type RowKey'):looks.index('impl Row {')]
same=test[test.index('fn storage_same('):test.index('#[test]\nfn proof_clone')]
Path('original.rs').write_text(buffer+row+same)
artifacts=[lib for line in Path('libs').read_text().splitlines() if line.startswith('-Ldependency=')
           for lib in Path(line.split('=',1)[1]).glob('libexact_game_store-*.rlib')]
assert len(artifacts)==1,artifacts
Path('proof-store').write_text(str(artifacts[0]))
