"""Use the public subset of the conversion for the unmodified Rust oracle."""
from pathlib import Path
import sys
here=Path(__file__).resolve().parent
sys.path.insert(0,str(here/'adapter'))
import install
install.chosen.remove(16)
install.live.remove('NameSpans')
install.chosen.remove(60)
code=install.wire().replace('use crate::{','use contract_syntax::{').replace('self.expression.map_or(0,|x|x.get())','0')
start=code.index('        *self=Span{')
end=code.index('\n',start)
code=code[:start]+code[end:]
code=code.replace('span=span.token();','').replace('let mut span=self.spans','let span=self.spans')
Path('vectors.rs').write_text(code+'\n'+(here/'vectors.rs').read_text())
