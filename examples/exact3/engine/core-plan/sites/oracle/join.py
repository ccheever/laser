from pathlib import Path

def read(path):
    return Path(path).read_text()

def join(folder=Path('..'),native=False):
    # Pull just the declarations we call from the unchanged vendor snapshot.
    text=read('vendor/base/006/text.lsrk')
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


def snapshots():
    published=sorted(p for p in Path('../../../base/snapshot').iterdir() if p.name.isdigit())
    found={}
    for path in sorted(Path('vendor/base').rglob('*.lsrk')):
        matches=[p.name for p in published if (p/path.name).is_file()
                 and (p/path.name).read_bytes()==path.read_bytes()]
        print(path,'matches',matches,flush=True)
        if not matches or matches[-1]!=published[-1].name:
            raise ValueError(f'{path} must match snapshot {published[-1].name}')
        found[str(path)]=matches
    if not found: raise ValueError('missing base dependency')
    return found
