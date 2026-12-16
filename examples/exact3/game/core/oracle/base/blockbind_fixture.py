"""Take the key and value types from the paged resource test."""
from pathlib import Path
import os

src = (Path(os.environ['RUST_TREE'])/'game/core/tests/paged.rs').read_text()
i = src.index('PagedMap<',src.index('struct Map {'))
Path('blockbind_def.rs').write_text('type Map = '+src[i:src.index('>',i)+1]+';\n')
