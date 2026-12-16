"""Every row generates one named K assertion. No Rust required at replay time."""
import struct
from pathlib import Path

def lit(h):
    return 'b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(h))+'"'

def string(text):
    return lit(text.encode().hex())

def bits(n):
    return int.from_bytes(struct.pack("<d",n or 0),"little")

texts=["Ag 12","Ag 12\nAg 12","Ag 12\nAg 12\nAg 12","Ag 12 Ag 12 Ag 12 Ag 12",
       "Ag 12 Ag 12","  Ag\t12\nAg\t12  ","Ag 12\nAg 12","A","AAAA","AV","A A",
       "é","👋🏽","AAA\nAA","NEW ARRIVALS","Ag 0123456789","0123456789"]

def reference(family,stage,index,identifier,v,lines):
    flags=sum(1<<i for i,key in enumerate(["italic","numeric","underline","strike","dynamic"]) if v.get(key))
    assert v["geometry"] is True
    text=texts.index(v["text"],3 if family==1 else 0)
    fields=[v["size"],v["weight"] or 0,v["alignment"],bits(v.get("lineHeight")),v.get("width",0),
            v.get("clamp",0),v.get("mode",0),lines,bits(v.get("kern")),bits(v.get("trackingDelta")),flags,text]
    packed=lit(struct.pack("<12Q",*fields).hex())
    return f"""var fields: FixedArray[u64,13]=fixed_new()
fields[12]=99
if not at_typography_reference(family: {family}, stage: {stage}, index: {index}, edit fields: fields.as_mut_slice()): return false
let expected={packed}
for i in 0..<12:
	if fields[i]!=expected.read_u64_le(i*8): return false
return fields[12]==99"""

def schedule(family,count,seeds,order):
    size=len(order)//10
    assert size==count*3*4*(len(seeds)+1)
    return f"""let rows={lit(order)}
for i in 0..<{size}:
	let at=i*5
	let expected=as_u64(rows.read_u32_le(at))|(as_u64(rows[at+4])<<32)
	if at_typography_presented(family: {family}, ordinal: i)!=expected: return false
return at_typography_presented(family: {family}, ordinal: {size})==0xffffffffffffffff"""

def body(kind,*args):
    if kind=="plan":
        _,nodes,bindings,expected=args
        return f"return at_selection_typography(nodes: {lit(nodes)}, bindings: {lit(bindings)})=={str(expected).lower()}"
    if kind=="frontend":
        _,message=args
        return f'return at_typography_matches(message: {string(message)}, required: b"letter-spacing")'
    if kind=="reference": return reference(*args)
    if kind=="schedule": return schedule(*args)
    if kind in ("change","marker","build"):
        return probe_input(kind,*args)
    names={"geometry":"pairs baselines expected_baselines pixels expected_pixels",
           "spacing":"values","ink":"flags sizes advances",
           "paragraph":"lines ink count expected_count mode expected_mode"}[kind].split()
    *data,expected=args
    assert len(names)==len(data)
    params=", ".join(n+": "+(lit(x) if isinstance(x,str) else str(x)) for n,x in zip(names,data))
    return f"return at_typography_{kind}({params})=={expected}"

def replay(rows):
    result=[]
    for i,(kind,*data) in enumerate(rows):
        inner=body(kind,*data).replace("\n","\n\t")
        result.append(f"pub fn test_at_typography_{kind}_{i}() -> bool:\n\tfacets fuel\n\t{inner}\n")
    return "\n".join(result)+Path("oracle/boundaries.lsrk").read_text()

def probe_input(kind,i,*data):
    if kind=="change":
        src,anchor,repl,first,answer=data
        n=len(answer.encode())
        return f"""var dst: FixedArray[u8,{n+1}]=fixed_new()
dst[{n}]=73
let used=at_typography_edit(source: {string(src)}, anchor: {string(anchor)}, replacement: {string(repl)}, first: {str(first).lower()}, edit dst: dst.as_mut_slice())
return used=={n} and dst[{n}]==73 and dst.as_slice().eq_at(0,{string(answer)})"""
    if kind=="marker":
        _,_,_,success,msg=data
        return f"""let message={string(msg)}
if not at_typography_probe(index: {i}, success: {str(success).lower()}, message:): return false
if at_typography_probe(index: {i}, success: {str(not success).lower()}, message:): return false
return not at_typography_probe(index: {i}, success: {str(success).lower()}, message: b"unrelated")"""
    names,defines,binary,_=data
    files="".join(n+"\0" for n in names)
    answer="".join("-D\0"+d+"\0" for d in defines)+files+"-o\0"+binary+"\0"
    n=len(answer.encode())
    return f"""var dst: FixedArray[u8,{n}]=fixed_new()
let used=at_typography_swift(index: {i}, files: {string(files)}, output: {string(binary)}, edit dst: dst.as_mut_slice())
return used=={n} and dst.as_slice().eq_at(0,{string(answer)})"""
