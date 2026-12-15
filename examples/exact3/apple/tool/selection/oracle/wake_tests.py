"""Compare opt-in callbacks and every source name with the reference."""
def typed_lines(i,r,literal):
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel",
           f"\tlet text={literal(r['names'])}",f"\tlet pool={literal(r['code'])}"]
    for k in ("typed_rows","headers","parts","sites","meta","sources","resources","slots","derives"):
        blob=b"".join(n.to_bytes(4,"little") for n in r[k])
        lines.extend([f"\tvar {k}_buf: FixedArray[u32, {max(1,len(r[k]))}]=fixed_new()",
            f"\tif not at_test_words(raw: {literal(blob.hex())}, edit words: {k}_buf.as_mut_slice()): return false",
            f"\tlet {k}={k}_buf.as_slice().take({len(r[k])})"])
    args="p: typed_rows, text:, pool:, "
    lines.append(f"\tif at_selection_classify_account({args}headers:, parts:)!={str(r['account']).lower()}: return false")
    if r["clocks"] is not None:
        lines.append(f"\tif at_selection_clock_entries({args}sites:)!={r['clocks']}: return false")
    if c:=r["collection"]:
        for k in ("application","name","order","operations"):
            lines.append(f"\tlet {k}={literal(c[k])}")
        lines.append("\tvar columns: FixedArray[u32, 7]=fixed_new()")
        for j,n in enumerate(c["columns"]):
            lines.append(f"\tcolumns[{j}]={n}")
        lines.append(f"\tif at_selection_origin_facts(p: typed_rows, text:, application:, name:, order:, operations:, columns: columns.as_slice())!={c['facts']}: return false")
    for k in ("nodes","bindings","spans","text"):
        lines.append(f"\tlet raw_{k}={literal(r[k])}")
    lines.append("\tvar result: FixedArray[u32, 12]=fixed_new()")
    call=("at_selection_typed_links(nodes: raw_nodes, bindings: raw_bindings, meta:, sources:, resources:, slots:, "
          "derives:, pool:, spans: raw_spans, text: raw_text, p: typed_rows, names: text, headers:, parts:, sites:, "
          f"origin: {str(bool(r['collection'])).lower()}, edit result: result.as_mut_slice().take_mut(")
    lines.extend(["\tresult[0]=99","\tresult[11]=79",f"\tif {call}10))!=2 or result[0]!=99: return false",
                  f"\tif {call}11))!=0 or result[11]!=79: return false"])
    for j,val in enumerate(r["typed_answer"]):
        lines.append(f"\tif result[{j}]!={val}: return false")
    if not r["collection"]:
        # Even a nonempty loan of write arguments is inert on an
        # ordinary product. Append independent format and geometry calls.
        tail = len(r["code"]) // 2
        other = literal(r["code"]+"211d211f")
        lines.extend(["\tvar unused: FixedArray[u32, 2]=fixed_new()",
                      f"\tunused[0]={tail}", "\tunused[1]=4"])
        ordinary = call.replace("pool:,", "pool: "+other+",").replace("sites:,", "sites: unused.as_slice(),")
        lines.append(f"\tif {ordinary}11))!=0 or result[11]!=79: return false")
        for j,val in enumerate(r["typed_answer"]):
            lines.append(f"\tif result[{j}]!={val}: return false")
    return "\n".join(lines+["\treturn true\n"])


def typed_comparison(r):
    from roster_tests import c_bytes
    lines=["{"]
    for k in ("names","code","nodes","bindings","spans","text"):
        b=bytes.fromhex(r[k])
        lines.append(f'LaserSliceU8 {k}={{(const uint8_t*){c_bytes(b)},{len(b)}}};')
    for k in ("typed_rows","headers","parts","sites","meta","sources","resources","slots","derives"):
        words=",".join(f"{n}u" for n in r[k]) or "0"
        lines.extend([f"static const uint32_t {k}_buf[]={{{words}}};",
                      f"LaserSliceU32 {k}={{{k}_buf,{len(r[k])}}};"])
    lines.append(f"if(laser_at_selection_classify_account(typed_rows,names,code,headers,parts,&got)||got!={int(r['account'])})return 1;")
    if r["clocks"] is not None:
        lines.append(f"if(laser_at_selection_clock_entries(typed_rows,names,code,sites,&id)||id!={r['clocks']})return 1;")
    if c:=r["collection"]:
        for k in ("application","name","order","operations"):
            b=bytes.fromhex(c[k])
            lines.append(f'LaserSliceU8 {k}={{(const uint8_t*){c_bytes(b)},{len(b)}}};')
        words=",".join(f"{n}u" for n in c["columns"])
        lines.append(f"static const uint32_t columns[]={{{words}}};")
        lines.append(f"if(laser_at_selection_origin_facts(typed_rows,names,application,name,order,operations,(LaserSliceU32){{columns,7}},&id)||id!={c['facts']})return 1;")
    want=",".join(str(n) for n in r["typed_answer"])
    lines.extend([f"const uint32_t answer[]={{ {want} }};", "uint32_t result[12]={99}; result[11]=79;"])
    call=("laser_at_selection_typed_links(nodes,bindings,meta,sources,resources,slots,derives,code,spans,text,"
          f"typed_rows,names,headers,parts,sites,{int(bool(r['collection']))},(LaserMutSliceU32){{result,")
    lines.append("if("+call+"10},&id)||id!=2||result[0]!=99)return 1;")
    lines.append("if("+call+"11},&id)||id||result[11]!=79||memcmp(result,answer,sizeof(answer)))return 1;")
    if not r["collection"]:
        tail = len(r["code"]) // 2
        extra = c_bytes(bytes.fromhex(r["code"]+"211d211f"))
        lines.extend([f"static const uint32_t unused[]={{{tail},4}};",
                      f"LaserSliceU8 other={{(const uint8_t*){extra},{tail+4}}};"])
        ordinary = call.replace(",code,", ",other,").replace(",sites,", ",(LaserSliceU32){unused,2},")
        lines.append("if("+ordinary+"11},&id)||id||result[11]!=79||memcmp(result,answer,sizeof(answer)))return 1;")
    return lines+["}"]


def sizes(r):
    p=r["wake_rows"]
    n=len(p)+len(r["code"])//2
    return n,2*n+8,1+(p[20]-p[19])//4

def test_lines(i,r,literal):
    if "typed_rows" in r: return typed_lines(i,r,literal)
    work,values,cap=sizes(r)
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
    for k in ("names","nodes","bindings","code","spans","text"):
        lines.append(f"\tlet {k}={literal(r[k])}")
    for k in ("wake_rows","derives"):
        size=len(r[k])
        blob=b"".join(n.to_bytes(4,"little") for n in r[k])
        lines.extend([f"\tvar {k}: FixedArray[u32, {max(1,size)}]=fixed_new()",
            f"\tif not at_test_words(raw: {literal(blob.hex())}, edit words: {k}.as_mut_slice()): return false"])
    lines.append(f"\tif at_selection_clock(p: wake_rows.as_slice(), text: names, pool: code)!={str(r['clock']).lower()}: return false")
    if r["app_sources"] is not None:
        lines.append(f"\tvar dst: FixedArray[u64, {cap+1}]=fixed_new()")
        call="at_selection_app_sources(p: wake_rows.as_slice(), text: names, edit dst: "
        lines.extend([f"\tvar short: FixedArray[u64, {max(1,cap-1)}]=fixed_new()",
                      "\tshort[0]=77",f"\tdst[{cap}]=88"])
        if cap>1:
            lines.append(f"\tif {call}short.as_mut_slice())!=-{cap} or short[0]!=77: return false")
        n=len(r["app_sources"])
        lines.extend([f"\tif {call}dst.as_mut_slice())!={n}: return false",
                      f"\tif dst[0]!={n} or dst[{cap}]!=88: return false"])
        for j,name in enumerate(r["app_sources"]):
            lines.append(f"\tif not at_selection_string_matches(spans:, text:, id: as_u32(dst[{j+1}]), word: {literal(name.encode().hex())}, fold: false): return false")
    lines.extend([f"\tvar work: FixedArray[u32, {work}]=fixed_new()",
        f"\tvar values: FixedArray[u64, {values}]=fixed_new()",
        f"\tlet rows=derives.as_slice().take({len(r['derives'])})",
        "\twake_rows[52]=19", "\twake_rows[55]=53"])
    call="at_selection_press_haptics(nodes:, bindings:, derives: rows, pool: code, spans:, text:, names:, edit p: wake_rows.as_mut_slice(), edit work: work.as_mut_slice(), edit values: values.as_mut_slice())"
    lines.extend([f"\tif {call}!={int(r['haptics'])}: return false",
                  "\treturn wake_rows[52]==19 and wake_rows[55]==53\n"])
    return "\n".join(lines)

def comparison(r):
    if "typed_rows" in r: return typed_comparison(r)
    work,values,cap=sizes(r)
    def lit(v):
        return '"'+''.join('\\x'+v[j:j+2] for j in range(0,len(v),2))+'"'
    lines=["{"]
    for k in ("names","nodes","bindings","code","spans","text"):
        lines.append(f'LaserSliceU8 {k}={{(const uint8_t*){lit(r[k])},{len(r[k])//2}}};')
    for k in ("wake_rows","derives"):
        words=",".join(f"{i}u" for i in r[k]) or "0"
        lines.extend([f"static uint32_t {k}_buf[]={{{words}}};",
                      f"LaserSliceU32 {k}={{{k}_buf,{len(r[k])}}};"])
    lines.append(f"if(laser_at_selection_clock(wake_rows,names,code,&got)||got!={int(r['clock'])})return 1;")
    if r["app_sources"] is not None:
        lines.append(f"uint64_t dst[{cap+1}]={{77}};dst[{cap}]=99;int64_t n;")
        call="laser_at_selection_app_sources(wake_rows,names,(LaserMutSliceU64){dst,"
        n=len(r["app_sources"])
        lines.extend([f"if({call}{cap-1}}},&n)||n!=-{cap}||dst[0]!=77)return 1;",
                      f"if({call}{cap}}},&n)||n!={n}||dst[0]!={n}||dst[{cap}]!=99)return 1;"])
        for j,name in enumerate(r["app_sources"]):
            lines.extend([f"{{uint32_t a,len;uint64_t x=dst[{j+1}];if(x>=spans.len/8)return 1;",
                          "memcpy(&a,spans.ptr+x*8,4);memcpy(&len,spans.ptr+x*8+4,4);",
                          f"if(len!={len(name.encode())}||memcmp(text.ptr+a,{lit(name.encode().hex())},len))return 1;}}"])
    lines.extend([f"uint32_t w[{work}];uint64_t vals[{values}];",
                  "LaserMutSliceU32 p={wake_rows_buf,wake_rows.len};",
                  "for(int j=52;j<56;j++)p.ptr[j]=11+j;"])
    call="laser_at_selection_press_haptics(nodes,bindings,derives,code,spans,text,names,p,"
    p=r["wake_rows"]
    exact=len(p)
    room=5+len(r["code"])+2*sum(p[i+1]//5 for i in range(p[6],p[7],4))
    result_at_minimum=int(r["haptics"]) if room<=exact else 2
    for nw,nv,result in [(0,values,2),(work,0,2),(exact-1,values,2),(work,exact-1,2),
                         (exact,exact,result_at_minimum),(work,values,int(r["haptics"]))]:
        lines.append(f"if({call}(LaserMutSliceU32){{w,{nw}}},(LaserMutSliceU64){{vals,{nv}}},&id)||id!={result})return 1;")
    return lines+["for(int j=52;j<56;j++)if(p.ptr[j]!=11+j)return 1;","}"]
