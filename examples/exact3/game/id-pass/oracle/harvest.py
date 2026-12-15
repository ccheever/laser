"""Use the original mesh builders and the setup of each geometry test."""
import os
from pathlib import Path
source=Path(os.environ['LANE_ROOT'],'rust/game/id-pass/tests/geometry.rs').read_text()
setup=source[source.index('const IDENTITY'):source.index('#[test]')]
cases=source.split('#[test]')[1:]
assert len(cases)==4
with Path(os.environ['S'],'fixtures.rs').open('w') as f:
    print('use exact_game_core::{Entity,Owner};', setup, 'fn fixtures(){',file=f)
    for i,c in enumerate(cases):
        begin=c.index('{')
        if i==2: begin=c.index('    let (fv, fi)')
        end=c.index('    let frame =') if i==2 else c.index('    let buf =')
        print('{',c[begin:end].lstrip('{'),'record(&scene);',file=f)
        if i==0:print(c[c.index('    let (sv, si)'):c.index('    let occ_buf')],'record(&occluded_scene);',file=f)
        print('}',file=f)
    print('}',file=f)
