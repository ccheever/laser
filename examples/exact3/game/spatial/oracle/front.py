"""Extract the original private Front implementation without changing its methods."""
import os,shutil,sys
from pathlib import Path
dst=Path(sys.argv[1])
root=Path(os.environ['RUST_TREE'])/'game/spatial/src'
shutil.copy(root/'shape.rs',dst)
s=(root/'near.rs').read_text()
items=(root/'members.rs').read_text()
s='''#![allow(unused)]
mod search{pub(crate) const SLACK:f64=1./(1u64<<40) as f64;}
mod shape;
use shape::{gap,reach,Wide};
use std::collections::BinaryHeap;
type Key=[i32;3];
'''+items[items.index('pub(crate) struct Item'):items.index('/// Which of the six')]+items[items.index('impl Item {'):items.index('    ///',items.index('pub fn spread'))]+'}\n'+s[s.index('type Pick'):s.index("impl View<'_>")]
(dst/'main.rs').write_text(s+Path('oracle/front.rs').read_text())
