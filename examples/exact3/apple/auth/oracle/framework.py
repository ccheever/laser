"""Run the real adapter against the same recording framework on either host."""
from pathlib import Path
from prepare import tree,work
import re

def framework(run,info):
    # No stock decision code in this executable. Use the native FFI
    # converters and Drop from the same prefix as the macOS driver.
    native=(tree/'apple/auth/src/security.rs').read_text()
    helpers=native[native.index('/// A Core Foundation object'):native.index('fn status(')]
    shim=Path('oracle/adapter/security.rs').read_text()
    fake=Path('oracle/inputs/security.rs').read_text()
    fake=fake.replace('use exact_apple_auth::','use crate::').replace('use super::sheet::lit;', 'use crate::lit;')
    (work/'recording.rs').write_text(fake)
    (work/'native.inc').write_text(helpers+shim)
    types=Path('oracle/adapter/keychain.rs').read_text()
    types=types[types.index('#[derive('):types.index('fn render(')]
    lit=Path('oracle/inputs/sheet.rs').read_text()
    lit=lit[lit.index('pub fn lit('):lit.index('fn page(')]
    main=work/'trace.rs'
    main.write_text('''#![allow(non_snake_case)]
include!(env!("AA_BINDING"));
mod recording;
fn main() { recording::traces(); }
'''+types+lit)
    binary=work/'trace'
    run('rustc','--edition=2021',main,'-Lnative='+str(work),'-lstatic=aa','-o',binary)
    stock=Path('oracle/vectors.lsrk').read_text()
    expected=''.join(re.findall(r'^pub fn test_aa_query_.*\n\t.*\n',stock,re.M))
    actual=run(binary)
    assert expected and actual==expected, 'adapter trace differs from Rust'
    info['framework_traces']=actual.count('pub fn test_aa_query_')
