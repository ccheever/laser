"""Small join containing only the operations used by page vectors."""
from pathlib import Path
import re
src='\n'.join(Path(p).read_text() for p in Path('modules').read_text().split())
for name in 'SpacePoint3 SpaceBox3 SpaceGraphSpan game_space_graph_box game_space_graph_cross game_space_zero game_space_meet game_space_contains game_space_finite'.split():
    print(re.search(r'^(?:pub )?(?:fn|record) '+name+r'\b[^\n]*\n(?:\t.*\n)+',src,re.M)[0])
print(Path('pages.lsrk').read_text())
print(Path('oracle/pages.lsrk').read_text())
