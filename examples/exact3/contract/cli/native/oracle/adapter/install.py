"""Replace complete Rust bodies only in a marked, disposable suite tree."""
from pathlib import Path
import hashlib

def install(work,rust):
    tree=work/'tree'
    assert (tree/'.cli-scratch-copy').is_file()
    src=tree/'contract/cli/src'
    original=(rust/'contract/cli/src/native.rs').read_text()
    bindings=Path(__file__).parent
    text=original
    for i,name in enumerate(('roster','data_words','hatch_words','hatches_on','hatch_rows')):
        start=text.index('{',text.index('pub fn '+name+'('))+1
        end=text.index('\n}',start)
        fn='project' if i==4 else 'names'
        arg='platform' if i==3 else '""'
        text=text[:start]+f'\n    transport::{fn}(manifest, {i}, {arg})'+text[end:]
    start=text.index('/// A hatch word and the platforms')
    end=text.index('/// A list of words an app declares', start)
    text=text[:start]+text[end:]
    start=text.index('fn words(manifest:')
    end=text.index('/// Every module tag',start)
    text=text[:start]+text[end:]
    text=text.replace('_ => words(manifest, kind),','_ => data_words(manifest),')
    text+='\nuse cli_k::words_abi;\nmod transport {\n'+(bindings/'words.rs').read_text()+'\n}\n'
    text+='// '+hashlib.sha256((work/'libcli_k.rlib').read_bytes()).hexdigest()+'\n'
    (src/'native.rs').write_text(text)
