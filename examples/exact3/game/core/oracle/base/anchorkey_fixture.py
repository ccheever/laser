"""Borrow the private Arc comparison and the append and read methods."""
from pathlib import Path
import os

src = (Path(os.environ['RUST_TREE'])/'game/core/src/view.rs').read_text()
a=src.index('#[derive(Clone)]\nstruct AnchorRevision')
b=src.index('type ReframeKey',a)
c=src.index('    pub fn with_anchor(')
d=src.index('\n    }',c)+6
e=src.index('    pub fn anchor(')
f=src.index('\n    }',e)+6
Path('anchorkey_def.rs').write_text(src[a:b]+'impl View {\n'+src[c:d]+
    "\n}\nimpl Visit<'_> {\n"+src[e:f]+'\n}\n')
