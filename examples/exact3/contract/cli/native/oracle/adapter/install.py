"""Replace complete Rust bodies only in a marked, disposable suite tree."""
from pathlib import Path
import hashlib

ENTRIES=('roster','data_words','hatch_words','hatches_on','hatch_rows','app_text')

def entry(i):
    if ENTRIES[i]=='app_text': return 'walk_transport::app_text(app_root)'
    fn='project' if i==4 else 'names'
    arg='platform' if i==3 else '""'
    return f'transport::{fn}(manifest, {i}, {arg})'

def controls(work,rust,original_probe,skip='',discard=''):
    source=(rust/'contract/cli/src/native.rs').read_text()
    headers=[]
    checks=[]
    for i,name in enumerate(ENTRIES):
        start=source.index('pub fn '+name+'(')
        signature=source[start:source.index('{',start)+1]
        body=entry(i)
        call=f'native::{name}(manifest'+(', platform' if i==3 else '')+')'
        if name=='app_text': call='native::app_text(app_root)'
        if name==skip: body=call
        if name==discard: body='let _ = '+body+'; '+call
        headers.append(signature+'\n    '+body+'\n}')
        actual=name+'(&m'+(', "linux"' if i==3 else '')+').unwrap()[0]'+('.0' if i==4 else '')
        if name=='app_text': actual='app_text(&root).trim_end()'
        checks.append(f'if {actual}!="-x" || CALLED.load(Ordering::SeqCst)&(1<<{i})==0 {{println!("bypassed {name}");std::process::exit(7);}}')
    (work/'bypass.rs').write_text(original_probe.replace('// ENTRIES','\n'.join(headers)).replace('// CHECKS','\n    '.join(checks)))

def install(work,rust):
    tree=work/'tree'
    assert (tree/'.cli-scratch-copy').is_file()
    src=tree/'contract/cli/src'
    original=(rust/'contract/cli/src/native.rs').read_text()
    bindings=Path(__file__).parent
    text=original
    for i,name in enumerate(ENTRIES):
        start=text.index('{',text.index('pub fn '+name+'('))+1
        end=text.index('\n}',start)
        text=text[:start]+f'\n    {entry(i)}'+text[end:]
    start=text.index('/// A hatch word and the platforms')
    end=text.index('/// A list of words an app declares', start)
    text=text[:start]+text[end:]
    start=text.index('fn words(manifest:')
    end=text.index('/// Every module tag',start)
    text=text[:start]+text[end:]
    text=text.replace('_ => words(manifest, kind),','_ => data_words(manifest),')
    text+='\nuse cli_k::words_abi;\nmod transport {\n'+(bindings/'words.rs').read_text()+'\n}\n'
    text+='\nuse cli_k::walk_abi;\nmod walk_transport {\n'+(bindings/'walk.rs').read_text()+'\n}\n'
    text+='// '+hashlib.sha256((work/'libcli_k.rlib').read_bytes()).hexdigest()+'\n'
    (src/'native.rs').write_text(text)
