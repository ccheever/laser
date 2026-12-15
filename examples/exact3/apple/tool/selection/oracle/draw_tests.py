"""Compare typed Canvas results, preserving order within each output stream."""
from roster_tests import c_bytes

CHECK=r"""
fn at_test_draw_stream(rows: Slice[u32], dst: Slice[u8], tag: u32, want: Slice[u8]) -> bool:
	facets fuel
	var p: u32=0
	var offset: u32=0
	let n=rows[0]
	for j in 0..<n:
		let at=2+j*3
		let end=rows[at+2]
		if end<offset or end>dst.len: return false
		if rows[at]==tag:
			if want.len-p<8 or want.read_u32_le(p)!=rows[at+1] or want.read_u32_le(p+4)!=end-offset: return false
			p+=8
			if want.len-p<end-offset: return false
			let right=want.tail(p)
			let left=dst.tail(offset)
			if base_compare(a: left.take(end-offset), b: right.take(end-offset))!=0: return false
			p+=end-offset
		offset=end
	return p==want.len and offset==dst.len
"""

COLUMNS=['nodes','bindings','code','spans','text','names']

def size(r):
    streams=[[(i,"") for i in r["draw_answer"]], r["refusals"],
             [] if r["single"] is None else [(0,r["single"])],r["warnings"]]
    def word(x):
        return x.to_bytes(4,"little")
    def pack(key,msg):
        s=msg.encode()
        return word(key)+word(len(s))+s
    want=[b''.join(pack(*row) for row in rows) for rows in streams]
    count=sum(map(len,streams))
    return want,len(r["nodes"])//66,256+len(r["text"]),count*3+2,sum(map(len,want))-8*count

def test_lines(i,r,literal):
    r=dict(r,ends=r["pairs"][1::3],arity=r["pairs"][2::3])
    want,n,c,m,k=size(r)
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
    for key in COLUMNS:
        lines.append(f"\tlet {key}={literal(r[key])}")
    for key in ["derives","surfaces","ends","arity"]:
        width=8 if key=="arity" else 4
        a=r[key]
        lines.append(f"\tvar {key}_buf: FixedArray[u{width*8}, {max(len(a),1)}]=fixed_new()")
        if width==4:
            data=b''.join(x.to_bytes(4,"little") for x in a)
            lines.append(f"\tif not at_test_words(raw: {literal(data.hex())}, edit words: {key}_buf.as_mut_slice()): return false")
        else:
            for j,x in enumerate(a):
                lines.append(f"\t{key}_buf[{j}]=(as_u64({x>>32})<<32)|as_u64({x&0xffffffff})")
        lines.append(f"\tlet {key}={key}_buf.as_slice().take({len(a)})")
    for key,typ,cap in [("ids",32,n),("colour",8,c),("rows",32,m),("dst",8,k)]:
        lines.extend([f"\tvar {key}: FixedArray[u{typ}, {cap+1}]=fixed_new()",f"\t{key}[{cap}]=93"])
    def call(reply):
        return ("at_selection_canvas_selection(nodes:, bindings:, derives:, surfaces:, pool: code, spans:, text:, "
                f"resident: {str(r['resident']).lower()}, completion: {reply}, names:, ends:, arity:, "
                "edit ids: ids.as_mut_slice(), edit colour: colour.as_mut_slice(), edit rows: rows.as_mut_slice(), edit dst: dst.as_mut_slice())")
    lines.extend([f"\tif {call(0)}!={-3 if r['asked'] else k}: return false",
                  f"\tif {call(r['complete'])}!={k}: return false",
                  f"\tif rows[0]!={(m-2)//3} or rows[1]!={int(r['undrawn'])}: return false",
                  f"\tif ids[{n}]!=93 or rows[{m}]!=93 or dst[{k}]!=93 or colour[{c}]!=93: return false"])
    for tag,values in enumerate(want,1):
        lines.append(f"\tif not at_test_draw_stream(rows: rows.as_slice(), dst: dst.as_slice().take({k}), tag: {tag}, want: {literal(values.hex())}): return false")
    return '\n'.join(lines+['\treturn true\n'])

def comparison(r):
    r=dict(r,ends=r["pairs"][1::3],arity=r["pairs"][2::3])
    want,n,c,m,k=size(r)
    lines=["{"]
    for key in COLUMNS:
        data=bytes.fromhex(r[key])
        lines.append(f"LaserSliceU8 {key}={{(const uint8_t*){c_bytes(data)},{len(data)}}};")
    for key in ["derives","surfaces","ends","arity"]:
        w=64 if key=="arity" else 32
        a=r[key]
        words=','.join(f"{x}ULL" for x in a) or "0"
        lines.extend([f"static const uint{w}_t {key}_buf[]={{{words}}};",
                      f"LaserSliceU{w} {key}={{{key}_buf,{len(a)}}};"])
    lines.append(f"uint32_t ids[{n+1}],rows[{m+1}];uint8_t colour[{c+1}],dst[{k+1}];")
    def call(reply,result,a=n,b=c,h=m,f=k):
        lines.extend([f"ids[{a}]=rows[{h}]=colour[{b}]=dst[{f}]=93;",
            f"if(laser_at_selection_canvas_selection(nodes,bindings,derives,surfaces,code,spans,text,{int(r['resident'])},{reply},names,ends,arity,"
            f"(LaserMutSliceU32){{ids,{a}}},(LaserMutSliceU8){{colour,{b}}},(LaserMutSliceU32){{rows,{h}}},(LaserMutSliceU8){{dst,{f}}},&end)"
            f"||end!={result}||ids[{a}]!=93||rows[{h}]!=93||colour[{b}]!=93||dst[{f}]!=93)return 1;"])
    if r["arity"]:
        lines.append("arity.len--;")
        call(0,-1)
        lines.append("arity.len++;")
    call(0,-3 if r["asked"] else k)
    if n:call(r["complete"],-1,a=n-1)
    for width in {m-1, max(0,m-2),max(0,m-3),1}:
        call(r["complete"],-1,h=width)
    if any("color-space" in s for _,s in r["refusals"]):call(r["complete"],-2,b=0)
    if k:call(r["complete"],k,f=k-1)
    call(r["complete"],k)
    lines.append(f"if(rows[0]!={(m-2)//3}||rows[1]!={int(r['undrawn'])})return 1;")
    for tag,values in enumerate(want,1):
        lines.extend(["{",f"const uint8_t *want=(const uint8_t*){c_bytes(values)};uint32_t at=0,offset=0;",
                      "for(uint32_t j=0;j<rows[0];j++){uint32_t *row=rows+2+3*j;uint32_t stop=row[2];",
                      f"if(stop<offset||stop>{k})return 1;if(row[0]=={tag}){{uint32_t size=stop-offset;",
                      f"if(at+8+size>{len(values)}||memcmp(row+1,want+at,4)||memcmp(&size,want+at+4,4)||memcmp(dst+offset,want+at+8,size))return 1;",
                      "at+=8+size;}offset=stop;}",f"if(at!={len(values)}||offset!={k})return 1;","}"])
    return lines+["}"]
