"""Replay every style callback, including the exact borrowed code range."""
def expected(r):
    assert r["first"] == [bool(r["reads"]), int(bool(r["reads"]))]
    for prop,start,size,word in r["reads"]:
        yield (b"\x01"+prop.to_bytes(2,"little")+start.to_bytes(4,"little")+size.to_bytes(4,"little")).hex(),word

def test_lines(i,r,literal):
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
    for k in ("events","bindings","code","spans","text"):
        lines.append(f"\tlet {k}={literal(r[k])}")
    for k in ("viewport_rows","fields","headers"):
        size=len(r[k])
        blob=b"".join(n.to_bytes(4,"little") for n in r[k])
        lines.extend([f"\tvar {k}_buf: FixedArray[u32, {max(1,size)}]=fixed_new()",
                      f"\tif not at_test_words(raw: {literal(blob.hex())}, edit words: {k}_buf.as_mut_slice()): return false",
                      f"\tlet {k}={k}_buf.as_slice().take({size})"])
    def test(fn,args,key):
        lines.append(f"\tif at_selection_{fn}({args})!={str(r[key]).lower()}: return false")
    args="resources: viewport_rows, fields:, spans:, text:"
    test("viewport_preferences",args,"prefs")
    test("fold_env",args+f", events:, bindings:, pool: code, splits: {r['splits']}","fold")
    test("sdui","headers:, bindings:, pool: code, spans:, text:","sdui")
    lines.append("\tvar cursor: FixedArray[u32, 3]=fixed_new()")
    call="at_selection_style_reads(bindings:, pool: code, edit cursor: cursor.as_mut_slice())"
    for row,word in expected(r):
        lines.extend([f"\tif not {call}: return false",
                      f"\tif not bindings.eq_at(cursor[0]*12, {literal(row)}): return false",
                      f"\tif not at_selection_string_matches(spans:, text:, id: cursor[2], word: {literal(word)}, fold: false): return false"])
    lines.append(f"\tif {call}: return false")
    visit="at_selection_style_visit(bindings:, pool: code, accepted: false, edit cursor: step.as_mut_slice())"
    accept=visit.replace("accepted: false","accepted: true")
    lines.extend(["\tvar step: FixedArray[u32, 3]=fixed_new()",
                  f"\tif {accept}!=3: return false"])
    for row,word in expected(r):
        lines.extend([f"\tif {visit}!=2: return false",
                      f"\tif not bindings.eq_at(step[0]*12, {literal(row)}): return false",
                      f"\tif not at_selection_string_matches(spans:, text:, id: step[2], word: {literal(word)}, fold: false): return false"])
    lines.extend([f"\tif {visit}!=0: return false",
                  "\tfor n in 0..<3: step[n]=0"])
    if r["first"][0]:
        lines.extend([f"\tif {visit}!=2: return false", f"\treturn {accept}==1\n"])
    else:
        lines.append(f"\treturn {visit}==0\n")
    return "\n".join(lines)


def comparison(r):
    def lit(v):
        return '"'+''.join('\\x'+v[j:j+2] for j in range(0,len(v),2))+'"'
    lines=["{"]
    for k in ("events","bindings","code","spans","text"):
        lines.append(f'LaserSliceU8 {k}={{(const uint8_t*){lit(r[k])},{len(r[k])//2}}};')
    for k in ("viewport_rows","fields","headers"):
        words=",".join(f"{i}u" for i in r[k]) or "0"
        lines.extend([f"static const uint32_t {k}_buf[]={{{words}}};",
                      f"LaserSliceU32 {k}={{{k}_buf,{len(r[k])}}};"])
    def test(fn,args,key):
        lines.append(f"if(laser_at_selection_{fn}({args},&got)||got!={int(r[key])})return 1;")
    args="viewport_rows,fields,spans,text"
    test("viewport_preferences",args,"prefs")
    test("sdui","headers,bindings,code,spans,text","sdui")
    lines.append("uint32_t cur[4]={0,0,0,99};LaserMutSliceU32 out={cur,3};")
    lines.append("if(laser_at_selection_style_reads(bindings,code,(LaserMutSliceU32){cur,2},&got)||got||cur[0]||cur[1]||cur[2])return 1;")
    call="laser_at_selection_style_reads(bindings,code,out,&got)"
    for row,word in expected(r):
        lines.extend([f"if({call}||!got||cur[3]!=99||cur[0]>=bindings.len/12||cur[2]>=spans.len/8)return 1;",
                    f"if(memcmp(bindings.ptr+cur[0]*12,{lit(row)},11))return 1;",
                    "{uint32_t a,n;memcpy(&a,spans.ptr+cur[2]*8,4);memcpy(&n,spans.ptr+cur[2]*8+4,4);",
                    f"if(n!={len(word)//2}||memcmp(text.ptr+a,{lit(word)},n))return 1;}}"])
    lines.append(f"if({call}||got||cur[3]!=99)return 1;")
    lines.extend(["memset(cur,0,3*sizeof(uint32_t));",
                  "if(laser_at_selection_style_visit(bindings,code,0,(LaserMutSliceU32){cur,2},&id)||id!=3)return 1;"])
    visit="laser_at_selection_style_visit(bindings,code,0,out,&id)"
    accept=visit.replace(",0,out",",1,out")
    lines.append(f"if({accept}||id!=3)return 1;")
    for row,word in expected(r):
        lines.extend([f"if({visit}||id!=2||cur[3]!=99||cur[0]>=bindings.len/12||cur[2]>=spans.len/8)return 1;",
                      f"if(memcmp(bindings.ptr+cur[0]*12,{lit(row)},11))return 1;",
                      "{uint32_t saved[4];memcpy(saved,cur,sizeof cur);",
                      f"if({accept}||id!=1||memcmp(saved,cur,sizeof cur))return 1;}}"])
    lines.append(f"if({visit}||id!=0||cur[3]!=99)return 1;")
    # Prove termination before exercising the consuming fold loop.
    test("fold_env",args+f",events,bindings,code,{r['splits']}","fold")
    return lines+["}"]
