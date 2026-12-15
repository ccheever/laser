from pathlib import Path
import struct
from collections import defaultdict


def join():
    text=Path("vendor/base/004/text.lsrk").read_text()
    validation=text[text.index("pub fn base_scalar("):text.index("// Case data")]
    src=Path("types.lsrk").read_text()+validation+Path("index/units.lsrk").read_text().split('\n',1)[1]
    for name in ['storage','geometry','membership','splice','updates','preview','projections','dispatch']:
        src+='\n'+Path('index',name+'.lsrk').read_text()
    return src


def suite(data):
    traces=defaultdict(bytearray)
    steps=0
    for line in data.splitlines():
        if not line.startswith('trace\t'):
            continue
        _,name,op,key,ends,args,status,results=line.split('\t')
        key=bytes.fromhex(key)
        ends,args,results=([int(i) for i in v.split(',') if i and i != "-"] for v in [ends,args,results])
        traces[name].extend([int(op),len(key),len(ends),len(args),int(status),len(results)])
        traces[name].extend(key)
        traces[name].extend(struct.pack('<%dI%dQ'%(len(ends),len(args)+len(results)),*ends,*args,*results))
        steps+=1
    from owner_replay import native_fields
    entry=native_fields(Path("oracle/replay.lsrk").read_text(), "index/owner.lsrk",
                        "cp_index_message", {"s": "cp_index_empty", "saved": "cp_index_empty"})
    for name,run in traces.items():
        literal=''.join('\\x%02x'%x for x in run)
        entry+=f'\npub fn test_cp_{name}() -> u32:\n\tfacets no_gc, fuel\n\treturn cp_trace(b"{literal}")\n'
    return entry,steps
