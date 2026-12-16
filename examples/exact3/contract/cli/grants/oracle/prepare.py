"""Harvest lexer calls without changing the assertions or expected outputs."""
import os
from pathlib import Path
import re, shutil

here=Path(__file__).parent
src=Path(os.environ['RUST_TREE'])/'contract/cli/src/grants/literals.rs'
code=src.read_text()
original, tests=code.split('#[cfg(test)]\nmod tests {')
Path('reference.rs').write_text(original)
names=re.findall(r'#\[test\]\s+fn (\w+)\(\)',tests)
assert len(names)==6
tests=tests.replace('#[test]','').replace('use super::{keys, literals};','''use crate::reference::keys;
    fn literals(s:&str,ts:bool)->Option<Vec<crate::reference::Lit>> {
        crate::example(s,ts);
        crate::reference::literals(s,ts)
    }''')
assert tests.count('crate::example')==1
Path('harvest.rs').write_text(tests[:tests.rindex('}')]+'pub fn run() {\n'+
    ''.join(name+'();\n' for name in names)+'}\n')
adapter=(here/'adapter/literals.rs').read_text()
for name in ['literals','keys','decode_grant']:
    pattern=rf'(pub\(super\) fn {name}\(.*?\) -> .*?\{{)'
    adapter,n=re.subn(pattern,r'\1\n    if crate::skip("'+name+'") {return None}',adapter)
    assert n==1
Path('reader.rs').write_text('use crate::cli_k;\n'+adapter)
for file in ['adapter/reader_link.rs','reader_cases.rs','collect_cases.rs']:
    shutil.copyfile(here/file,Path(file).name)
