"""Replace only the named Rust implementation bodies in the disposable tree."""
from pathlib import Path
import re

from check import OUT, RUST, join, native
from workspace import put

BASE=Path(__file__).resolve().parents[1]
PRODUCERS=[
    ('inline','pieces'),('justify_spaces','controls'),('leading','controls'),
    ('leading','mixed'),('bidi_wrap','controls'),('bidi_pieces','controls'),
    ('trailing_space','controls'),('vertical_align','controls'),
    ('wrapping','pre_wrap'),('wrapping','justify'),('wrapping','long_words'),
    ('wrapping','last_space'),('repairs','controls'),
    ('paragraph_edges','cases'),('paragraph_edges','placed'),
]


def replace(source,fn,body):
    start=re.search(r'^(?:pub\(super\) )?fn '+fn+r'\(',source,re.M).end()
    opening=source.index('{',start)
    closing=source.index('\n}',opening)
    return source[:opening+1]+'\n    '+body+source[closing:]


def attach(root):
    lib=OUT/'inline.lsrk'
    lib.write_text(join([BASE/f for f in (BASE/'join.txt').read_text().splitlines()]))
    counts=native(lib)
    src=root/'layout/corpus/src'
    dest=src/'controls'
    original=RUST/'layout/corpus/src/controls'
    binding='''\n#[cfg(test)]
#[link(name="inline",kind="static")] extern "C" {}
#[cfg(test)]
#[allow(dead_code,unused_imports)]
mod lc_inline_abi { include!(concat!(env!("LC_LIB"),"/inline.rs")); }
'''
    put(src/'main.rs',(src/'main.rs').read_bytes()+binding.encode())
    put(dest/'mod.rs',(original/'mod.rs').read_bytes()+b'\n#[cfg(test)] mod lc_batch;\n')
    put(dest/'lc_batch.rs',(BASE/'oracle/adapter/batch.rs').read_bytes())
    mods={}
    for index,(module,fn) in enumerate(PRODUCERS):
        name=module+'.rs'
        body=f'super::lc_batch::cases({index})'
        if fn=='mixed':
            # The LTR traversal is the suffix of controls, but direct
            # callers also need to be able to request it independently.
            body='super::lc_batch::cases(match direction { Direction::Rtl => 3, Direction::Ltr => 15 })'
        source=mods.get(name,(original/name).read_text())
        mods[name]=replace(source,fn,body)
    for name,source in mods.items():
        put(dest/name,source.encode())
    return {'producers':len(PRODUCERS),'lean':counts}
