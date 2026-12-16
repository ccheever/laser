from pathlib import Path
import shutil,hashlib,subprocess
from .compile import install_calls

adapter=Path(__file__).resolve().parent
def install(tree,rust,work):
    assert tree.resolve()!=rust.resolve() and (tree/'.vocab-scratch').exists()
    subprocess.run(['rustc','--edition=2024','--crate-name','vocab_k','--crate-type','rlib','-O','tryabi/tryout.rs','-L','native=.','-l','static=tryout','-o','libvocab_k.rlib'],cwd=work,check=True)
    subprocess.run(['rustc','--edition=2024','--crate-name','vocab_turn','--crate-type','rlib','-O','turn/abi/compile.rs','-L','native=turn','-l','static=turn','-o','libvocab_turn.rlib'],cwd=work,check=True)
    digest=hashlib.sha256((work/'libvocab_k.rlib').read_bytes()+(work/'libvocab_turn.rlib').read_bytes()).hexdigest()
    dest=tree/'contract/cli/src'
    source=rust/'contract/cli/src'
    install_calls(source,dest)
    def text(name):return (adapter/name).read_text()
    def tests(name):
        s=(source/name).read_text()
        return s[s.index('#[cfg(test)]\nmod tests {'):]
    f=(source/'functions.rs').read_text()
    header=f[:f.index('/// The grammar,')]+f[f.index('/// One row'):f.index("/// The roster's signature:")]
    (dest/'functions.rs').write_text(header+text('functions.rs')+'\n// '+digest+'\n'+tests('functions.rs'))
    copy=text('functions.rs').split('fn decode(')[0]
    (dest/'vocab.rs').write_text('use vocab_k;\n'+text('vocab.rs').replace('crate::vocab_k::','vocab_k::')+'\n#[cfg(test)] mod views;\n#[cfg(test)] mod card;\n#[cfg(test)] mod concepts;\n#[cfg(test)] use vocab_k::ffi;\n#[cfg(test)]\n'+copy[copy.index('fn copied'):])
    (dest/'vocab/card.rs').write_text(text('card.rs')+'\n'+tests('vocab/card.rs'))
    shutil.copyfile(adapter/'views.rs',dest/'vocab/views.rs')
    shutil.copyfile(adapter/'concepts.rs',dest/'vocab/concepts.rs')
    for name in ['functions.rs','vocab/card.rs']:
        assert (dest/name).read_text().endswith(tests(name))
    for name in ['vocab.rs','vocab/entries.rs','docs.rs']:
        filename=Path('contract/cli/tests/it')/name
        assert (tree/filename).read_bytes()==(rust/filename).read_bytes()
