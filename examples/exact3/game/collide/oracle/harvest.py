import os, re
from pathlib import Path
parts = Path(os.environ['LANE_ROOT'],'rust/game/collide/tests/collide/parts.rs').read_text()
Path(os.environ['S'],'cells.rs').write_text(re.search(r'const CELLS:.*?\n\];',parts,re.S)[0])
wide=Path(os.environ['LANE_ROOT'],'rust/game/collide/src/wide.rs').read_text()
Path(os.environ['S'],'round.rs').write_text(wide[wide.index('pub fn below'):wide.index('/// Clamps')])
contacts=Path(os.environ['LANE_ROOT'],'rust/game/collide/tests/collide/contacts.rs').read_text()
given=contacts.split('let given = vec![')[1].split('];')[0]
Path(os.environ['S'],'contacts.rs').write_text('vec!['+given+']')
fallback=Path(os.environ['LANE_ROOT'],'rust/game/collide/tests/fallback_contract.rs').read_text()
Path(os.environ['S'],'rotations.rs').write_text(fallback[fallback.index('const PAST:'):fallback.index('const ZERO:')])
