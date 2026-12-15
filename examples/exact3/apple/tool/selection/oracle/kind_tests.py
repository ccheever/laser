"""Check the exact order of messages and of node IDs inside each group."""
def packet(rows):
    out=bytearray()
    for key,description,guidance,ids in rows:
        for s in (key,description,guidance):
            assert '\0' not in s
            out.extend(s.encode()+b'\0')
        out.extend(len(ids).to_bytes(4,'little'))
        for node in ids:
            out.extend(node.to_bytes(4,'little'))
    return out

def test_lines(i,r,literal):
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
    for k in ("nodes","bindings","code","spans","text"):
        lines.append(f"\tlet {k}={literal(r[k])}")
    blob=b"".join(n.to_bytes(4,"little") for n in r["derives"])
    count=len(r["nodes"])//66
    lines.extend([f"\tvar buf: FixedArray[u32, {max(1,len(r['derives']))}]=fixed_new()",
                  f"\tif not at_test_words(raw: {literal(blob.hex())}, edit words: buf.as_mut_slice()): return false",
                  f"\tlet derives=buf.as_slice().take({len(r['derives'])})",
                  f"\tvar kinds: FixedArray[u32, {max(1,count)}]=fixed_new()"])
    for j,rows in enumerate(r["kind_rows"]):
        data=packet(rows)
        n=len(data)
        call=(f"at_selection_kind_refusals(nodes:, bindings:, derives:, pool: code, spans:, text:, draws: {str(bool(j)).lower()}, "
              "edit kinds: kinds.as_mut_slice(), edit dst: ")
        if n:
            lines.extend([f"\tvar short{j}: FixedArray[u8, {n-1}]=fixed_new()",
                          f"\tshort{j}[0]=33",f"\tshort{j}[{n-2}]=77",
                          f"\tif {call}short{j}.as_mut_slice())!=-{n}: return false",
                          f"\tif short{j}[0]!=33 or short{j}[{n-2}]!=77: return false"])
        lines.extend([f"\tvar out{j}: FixedArray[u8, {n+1}]=fixed_new()",f"\tout{j}[{n}]=99",
                      f"\tif {call}out{j}.as_mut_slice())!={n}: return false",
                      f"\tif out{j}[{n}]!=99: return false"])
        if n:
            lines.append(f"\tif not out{j}.as_slice().eq_at(0, {literal(data.hex())}): return false")
    return "\n".join(lines+["\treturn true\n"])

def comparison(r):
    def lit(v):
        return '"'+''.join('\\x'+v[j:j+2] for j in range(0,len(v),2))+'"'
    lines=["{"]
    for k in ("nodes","bindings","code","spans","text"):
        lines.append(f'LaserSliceU8 {k}={{(const uint8_t*){lit(r[k])},{len(r[k])//2}}};')
    words=",".join(f"{i}u" for i in r['derives']) or "0"
    count=len(r['nodes'])//66
    lines.extend([f"static const uint32_t buf[]={{{words}}};",
                  f"LaserSliceU32 derives={{buf,{len(r['derives'])}}};uint32_t kinds[{count+1}];kinds[{count}]=98;"])
    for j,rows in enumerate(r["kind_rows"]):
        data=packet(rows)
        n=len(data)
        lines.append(f"{{int64_t end;uint8_t out[{n+1}];memset(out,77,sizeof out);")
        def call(k,m):
            return (f"laser_at_selection_kind_refusals(nodes,bindings,derives,code,spans,text,{j},"
                    f"(LaserMutSliceU32){{kinds,{k}}},(LaserMutSliceU8){{out,{m}}},&end)")
        if count:
            lines.append(f"if({call(count-1,n)}||end!=-1||out[0]!=77)return 1;")
        if n:
            lines.append(f"if({call(count,n-1)}||end!=-{n})return 1;")
            lines.append(f"for(int a=0;a<={n};a++)if(out[a]!=77)return 1;")
        lines.append(f"if({call(count,n)}||end!={n}||kinds[{count}]!=98||out[{n}]!=77||memcmp(out,{lit(data.hex())},{n}))return 1;}}")
    return lines+["}"]
