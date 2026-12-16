"""Borrow Input::push and Pending::arguments on the storage those bodies access."""
from pathlib import Path
import os

core = Path(os.environ["RUST_TREE"])/"game/core"
s = (core/"src/input.rs").read_text()
p = (core/"tests/held.rs").read_text()
push = s[s.index('    pub(crate) fn push(&mut self, event: InputEvent)'):s.index('    pub(crate) fn check_press(')]
args = s[s.index('    pub(crate) fn arguments(&mut self)'):s.index('\n}',s.index('    pub(crate) fn arguments(&mut self)'))]
pointer = p[p.index('fn pointer('):p.index('/// What a host')]
Path('loanq_def.rs').write_text(pointer+'impl Queue {\n'+push+'}\nimpl Pending {\n'+args+'\n}\n')
