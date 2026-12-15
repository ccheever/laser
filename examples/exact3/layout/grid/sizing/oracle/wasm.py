"""Bound the replay's arena rows on wasm32, which lacks the arena runtime.

Generate only storage accessors from the joined K records. Each array
stores a length and 32 rows in depth-first field order. No Rust input.
"""
import re

CAP=32

def bounded(source):
    fields={}
    for name,body in re.findall(r"(?m)^(?:pub )?record (\w+):\n((?:\t\w+: \w+\n)+)",source):
        fields[name]=re.findall(r"(\w+): (\w+)",body)
    arenas=dict(re.findall(r"(\w+): Arena\[(\w+)\]",source))
    helpers=[]
    for typ in sorted(set(arenas.values())):
        stores=[]
        def record(t,path):
            if t in fields:
                parts=[key+": "+record(child,path+"."+key) for key,child in fields[t]]
                return t+"("+", ".join(parts)+")"
            expr="row"
            for j,key in enumerate(path.split(".")[1:]):
                expr+="."+key
                if j==0 and path.count(".")==2:
                    if f"\tlet nested_{key}={expr}" not in stores:
                        stores.append(f"\tlet nested_{key}={expr}")
                    expr="nested_"+key
            offset=sum("buf[" in x for x in stores)+1
            if t=="bool":
                stores.append(f"\tbuf[at+{offset}]=0\n\tif {expr}: buf[at+{offset}]=1")
                return f"buf[at+{offset}]!=0"
            stores.append(f"\tbuf[at+{offset}]=as_u64({expr})")
            return f"as_{t}(buf[at+{offset}])"
        value=record(typ,"row")
        stride=sum("buf[" in x for x in stores)
        array=f"FixedArray[u64, {1+CAP*stride}]"
        source=source.replace(f"Arena[{typ}]",array)
        helpers.append(f"""
fn gd_sz_get_{typ}(buf: {array}, index: u32) -> {typ}:
	let at=index*{stride}
	return {value}

fn gd_sz_set_{typ}(edit buf: {array}, index: u32, row: {typ}) -> bool:
	let at=index*{stride}
{chr(10).join(stores)}
	return true

fn gd_sz_push_{typ}(edit buf: {array}, row: {typ}) -> bool:
	let index=as_u32(buf[0])
	if index>={CAP}: return false
	let _=gd_sz_set_{typ}(edit buf:, index:, row:)
	buf[0]=as_u64(index+1)
	return true
""")
    source=source.replace("arena_new(0)","fixed_new()")
    source=source.replace("for i in 0..<tracks.len:","let end=tracks.len\n\t\tfor i in 0..<end:")
    for buf,typ in arenas.items():
        name=r"\b"+buf
        source=re.sub(name+r"\[([^\]]+)\]=(\w+)",rf"let _=gd_sz_set_{typ}(edit buf: {buf}, index: \1, row: \2)",source)
        source=re.sub(name+r"\[([^\]]+)\]",rf"gd_sz_get_{typ}(buf: {buf}, index: \1)",source)
        source=re.sub(name+r"\.len",f"as_u32({buf}[0])",source)
        source=re.sub(name+r"\.pop\(\)",f"{buf}[0]={buf}[0]-1",source)
        source=re.sub(name+r"\.push\(",f"gd_sz_push_{typ}(edit buf: {buf}, row: ",source)
    assert "Arena[" not in source and ".push(" not in source
    return source+"\n".join(helpers)
