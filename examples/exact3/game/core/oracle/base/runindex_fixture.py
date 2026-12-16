"""Compile the actual hybrid lookup from present/scopes.rs."""
from pathlib import Path
import os

src = (Path(os.environ['RUST_TREE'])/'game/core/src/present/scopes.rs').read_text()
i = src.index('pub(super) struct Declarations')
declarations = src[src.rindex('#[derive',0,i):src.index('impl Clone for Declarations',i)]
j = src.index('    pub(super) fn declare(&mut self,')
Path('declare.rs').write_text(declarations+'impl Run {\n'+src[j:src.index('\n}',j)+2]+'\n')
