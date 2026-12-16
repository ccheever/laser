"""Verify both Unicode projections against the toolchain used for harvesting."""
import ast,re
from join_wn import root,lower,Path

def check(run):
    def extract(path,name):
        data=re.search(r'^const '+name+r': Slice\[u8\]=(b".*")$',path.read_text(),re.M)
        Path(name).write_bytes(ast.literal_eval(data[1]))
    text=lower/'vendor/base/text.lsrk'
    for name in ('BASE_PAGES','BASE_FLAGS'):
        extract(text,name)
    extract(root/'vendor/contract/syntax/lex/debug_ranges.lsrk','CS_DEBUG_RANGES')
    run('unicode-build','rustc','--edition=2021','-O',root/'oracle/unicode_tables.rs','-o','unicode_tables')
    return int(run('unicode-check','./unicode_tables'))
