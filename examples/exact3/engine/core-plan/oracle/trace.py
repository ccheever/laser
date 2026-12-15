from pathlib import Path
import struct
from collections import defaultdict


def join():
    text=Path("vendor/base/text.lsrk").read_text()
    validation=text[text.index("pub fn base_scalar("):text.index("// Case data")]
    src=Path("types.lsrk").read_text()+validation+Path("index/units.lsrk").read_text().split('\n',1)[1]
    for name in ['storage','geometry','membership','splice','updates','preview','projections','dispatch']:
        src+='\n'+Path('index',name+'.lsrk').read_text()
    return src


def suite(data):
    traces=defaultdict(bytearray)
    steps=0
    previews=[]
    for line in data.splitlines():
        if not line.startswith('trace\t'):
            continue
        _,name,op,key,ends,args,status,results=line.split('\t')
        key=bytes.fromhex(key)
        ends,args,results=([int(i) for i in v.split(',') if i and i != "-"] for v in [ends,args,results])
        if name=="parallel_previews":
            previews.append((int(op),key,ends,args,int(status),results))
            steps+=1
            continue
        if op == "53":
            # The native adapter also compares the Debug spelling.
            assert key and not ends and not args and 0 < len(results) <= 255
            key = b""
        if op in ("40", "41"):
            assert len(results)==(5 if op=="40" else 9) and not ends and int(status)==0
            ends=[len(key)]
            key+=struct.pack(f"<{len(results)}Q",*results)
            results=[]
        traces[name].extend([int(op),len(key),len(ends),len(args),int(status),len(results)])
        traces[name].extend(key)
        traces[name].extend(struct.pack('<%dI%dQ'%(len(ends),len(args)+len(results)),*ends,*args,*results))
        steps+=1
    from owner_replay import native_fields
    entry=native_fields(Path("oracle/replay.lsrk").read_text(), "index/owner.lsrk",
                        "cp_index_host", {"pool": "cp_preview_empty", "s": "cp_index_empty", "saved": "cp_index_empty"})
    for name,run in traces.items():
        literal=''.join('\\x%02x'%x for x in run)
        entry+=f'\npub fn test_cp_{name}() -> u32:\n\tfacets no_gc, fuel\n\treturn cp_trace(b"{literal}")\n'
    if previews:
        entry+=preview_test(previews)
    return entry,steps


def preview_test(frames):
    # Exercise two independent loans over exactly one immutable tree.
    start, replace, *edits = frames
    assert start[0]==0 and replace[0]==4 and start[4]==replace[4]==0
    keys="".join("\\x%02x"%v for v in replace[1])
    lines = [
        "pub fn test_cp_parallel_previews() -> u32:",
        "facets no_gc, fuel",
        "var s=cp_index_empty()",
        "var nodes: Arena[CpIndexNode]=arena_new(0)",
        "var bytes: Arena[u8]=arena_new(0)",
        "var a: Arena[CpIndexPreview]=arena_new(0)",
        "var b: Arena[CpIndexPreview]=arena_new(0)",
        "var msg: FixedArray[u64,10]=fixed_new()",
        f"var ends: FixedArray[u32,{len(replace[2])}]=fixed_new()",
        f"if cp_size_index_new(edit s:, edit nodes:, estimate: {start[3][0]})!=0: return 1",
        f"msg[0]={replace[3][0]}",
    ]
    lines.extend(f"ends[{i}]={v}" for i,v in enumerate(replace[2]))
    lines.append(f'if cp_size_index_replace_keys(edit s:, edit nodes:, edit bytes:, key_data: b"{keys}", ends: ends.as_slice(), edit msg: msg.as_mut_slice())!=0: return 2')
    lines.append(f'if s.entries!={replace[5][9]}: return 3')
    for i,(op,_,_,args,status,values) in enumerate(edits,3):
        assert op in (38,39)
        view="a" if op==38 else "b"
        lines.extend([
            "s.entries=0",
            f"if cp_preview_set(edit s:, nodes:, edit view: {view}, row: {args[0]}, value: {args[1]})!={status}: return {10*i}",
            f"if cp_preview_total(edit s:, nodes:, view: a)!={values[0]}: return {10*i+1}",
            f"if cp_preview_total(edit s:, nodes:, view: b)!={values[1]}: return {10*i+2}",
            f"if f64_to_bits(cp_index_total(edit s:, nodes:))!={values[2]}: return {10*i+3}",
            f"if s.entries!={values[3]}: return {10*i+4}",
        ])
    lines.append("return 0")
    return "\n"+lines[0]+"\n\t"+"\n\t".join(lines[1:])+"\n"
