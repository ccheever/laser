from pathlib import Path
import re
s=Path('text/typeset/tests/boundary.rs').read_text()
names=re.findall(r'#\[test\]\s+fn (\w+)\(',s)
assert len(names)==12
s=s.replace('use exact_text_typeset::*;', '''use exact_text_typeset::{Refusal, ParagraphLines, Typesetter};
use super::{EngineTypesetter, lines, rest, law};''')
s=s.replace('#[test]','').replace('//!','//')
Path('src/cases.rs').write_text(s+'\npub fn run(){' + ''.join(n+'();' for n in names)+'}\n')
