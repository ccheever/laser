from pathlib import Path

def read(path):
    return Path(path).read_text()

def join(folder=Path('..'),native=False):
    # Pull just the declarations we call from the unchanged vendor snapshot.
    text=read('vendor/base/004/text.lsrk')
    schema=read('vendor/schema/common.lsrk')
    wire=read('vendor/eval/wire.lsrk')
    nodes=read('vendor/schema/node.lsrk')
    enums=read('vendor/schema/enums.lsrk')
    types='from "types.lsrk" import CpSite' if native else read(folder/'types.lsrk')
    src=[types,text[text.index('pub fn base_scalar'):text.index('// Case data')],
         schema.splitlines()[0],schema[schema.index('fn sc_flag'):schema.index('fn sc_finite')],
         nodes[:nodes.index('@export_abi\nfn sc_object_size')],enums[:enums.index('@export_abi\nfn sc_hash_word')],
         wire.splitlines()[0]]
    selected,*fragments=read('join.txt').splitlines()
    assert read(selected)==('\n'.join(src[2:6])).rstrip()+'\n'
    for name in fragments:
        src.append(read(name))
    return '\n'.join(src)
