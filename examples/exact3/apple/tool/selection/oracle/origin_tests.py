"""Check constructor, feature set, link selection and registry fragments."""
from roster_tests import c_bytes

def envelope(r,registry):
    data=bytes.fromhex(r["origin_wire"])
    a=r["product" if registry else "answer"]
    router=None
    if registry and "Ok" in a:
        (header,swift),router=a["Ok"]
        msg=len(header.encode()).to_bytes(4,"little")+header.encode()+swift.encode()
    else:
        msg=a.get("Err","").encode()
    sizes=(max(1,len(data)), max(128,len(data)), max(64,len(data)//16), max(1,len(msg)),max(1,len(data)))
    value=len(msg) if registry else a.get("Ok",len(msg))
    return data, msg, int("Err" in a), value, sizes, router


def wire_test(i,r,literal):
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel", f"\tlet data={literal(r['origin_wire'])}",
           "\tvar result: FixedArray[u64, 2]=fixed_new()"]
    rows=[envelope(r,reg) for reg in (False,True)]
    sizes=[max(a,b) for a,b in zip(rows[0][4],rows[1][4])]
    loans=[]
    for k,t,n in zip(["normalized","scratch","map","message","packed"],["u8","u32","u64","u8","u8"],sizes):
        lines.append(f"\tvar {k}: FixedArray[{t}, {n}]=fixed_new()")
        loans.append(f"edit {k}: {k}.as_mut_slice()")
    for reg,(_,msg,status,value,_,router) in enumerate(rows):
        fn="origin_registry("+loans[4]+", " if reg else "origin("
        lines.extend([f"\tlet status{reg}=at_selection_wire_{fn}data:, "+", ".join(loans[:4])+", edit result: result.as_mut_slice())",
                      f"\tif status{reg}!={status} or result[0]!={value}: return false",
                      f"\tif not message.as_slice().eq_at(0,{literal(msg.hex())}): return false"])
        if router is not None: lines.append(f"\tif result[1]!={int(router)}: return false")
    return "\n".join(lines+["\treturn true\n"])


def wire_comparison(r):
    return envelope_case(r,False)+envelope_case(r,True)


def envelope_case(r,registry):
    data,msg,status,value,sizes,router=envelope(r,registry)
    lines=["{",f"LaserSliceU8 bytes={{(const uint8_t*){c_bytes(data)},{len(data)}}};",
           "uint64_t result[3]={0,0,67}, cap[5]={0};uint32_t tag;"]
    args=[]
    for j,(t,n) in enumerate(zip([8,32,64,8,8],sizes)):
        lines.append(f"uint{t}_t buf{j}[{n+1}]={{0}}; buf{j}[{n}]=91;")
        args.append(f"(LaserMutSliceU{t}){{buf{j},cap[{j}]}}")
    fn="origin_registry("+args[4]+"," if registry else "origin("
    call="laser_at_selection_wire_"+fn+"bytes,"+",".join(args[:4])+",(LaserMutSliceU64){result,"
    lines.extend([f"if({call}1}},&tag)||tag!=37)return 1;",
                  "for(;;){",
                  f"if({call}2}},&tag))return 1;",
                  "if(tag!=UINT32_MAX)break;",
                  "uint64_t limit[5]={"+",".join(map(str,sizes))+"};",
                  f"if(result[0]>{3+registry}||result[1]<=cap[result[0]]||result[1]>limit[result[0]])return 1;",
                  "cap[result[0]]=result[1];}",
                  f"if(tag!={status}||result[0]!={value}||result[2]!=67||memcmp(buf3,{c_bytes(msg)},{len(msg)}))return 1;"])
    if router is not None: lines.append(f"if(result[1]!={int(router)})return 1;")
    lines.extend(f"if(buf{j}[{n}]!=91)return 1;" for j,n in enumerate(sizes))
    return lines+["}"]


def recipe(r):
    ctor=["exact_origin_links_create_flat","exact_origin_links_create_projected",
          "exact_origin_links_create_notebook"].index(r["constructor"])
    feats=[[],["--features","projected-order"],["--features","notebook-write-stamps"]].index(r["features"])
    return ctor+((1+feats)<<8)+([0,8,40][r["mode"]]<<16)

def suffix(r):
    c,swift=[s.encode() for s in r["suffix"]]
    return len(c).to_bytes(4,"little")+c+swift

def test_lines(i,r,literal):
    if 'origin_wire' in r: return wire_test(i,r,literal)
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
    if "opener" in r:
        from link_tests import OPENERS
        flags=f"wall: {str(r['wall']).lower()}, elapsed: {str(r['elapsed']).lower()}"
        out=suffix(r)
        lines.append(f"\tif at_selection_opener({flags})!={OPENERS.index(r['opener'])}: return false")
        name=r["opener"].encode()
        token=OPENERS.index(r["opener"])
        lines.extend([f"\tvar word: FixedArray[u8, {len(name)+1}]=fixed_new()",
                      f"\tword[{len(name)}]=19",
                      f"\tif at_selection_opener_text(code: {token}, edit dst: word.as_mut_slice().take_mut({len(name)}))!={len(name)}: return false",
                      f"\tif word[{len(name)}]!=19 or not word.as_slice().eq_at(0,{literal(name.hex())}): return false"])
        expr=f"at_selection_origin_suffix({flags}, edit dst: dst.as_mut_slice())"
    else:
        f,k=r["facts"],r["mode"]
        lines.extend([f"\tif at_selection_origin_kind(facts: {f})!={r['selected']}: return false",
                      f"\tif at_selection_origin_recipe(kind: {k})!={recipe(r)}: return false"])
        args=b"\x00".join(x.encode() for x in [r["constructor"],*r["features"]])
        size=len(args)
        lines.extend([f"\tvar args: FixedArray[u8, {size+1}]=fixed_new()",
                      f"\targs[{size}]=43",
                      f"\tif at_selection_origin_arguments(recipe: {recipe(r)}, edit dst: args.as_mut_slice().take_mut({size}))!={size}: return false",
                      f"\tif args[{size}]!=43 or not args.as_slice().eq_at(0,{literal(args.hex())}): return false"])
        out=(r["reason"] or "").encode()
        expr=f"at_selection_origin_check(facts: {f}, kind: {k}, name: {literal(r['name'].encode().hex())}, edit dst: dst.as_mut_slice())"
    n=len(out)
    lines.extend([f"\tvar dst: FixedArray[u8, {n+1}]=fixed_new()",f"\tdst[{n}]=67",
                  f"\tif {expr}!={n}: return false",
                  f"\treturn dst[{n}]==67 and dst.as_slice().eq_at(0,{literal(out.hex())})\n"])
    return "\n".join(lines)

def comparison(r):
    if 'origin_wire' in r: return wire_comparison(r)
    lines=["{"]
    if "opener" in r:
        from link_tests import OPENERS
        args=f"{int(r['wall'])},{int(r['elapsed'])}"
        lines.append(f"if(laser_at_selection_opener({args},&id)||id!={OPENERS.index(r['opener'])})return 1;")
        name=r["opener"].encode()
        token=OPENERS.index(r["opener"])
        n=len(name)
        lines.extend([f"uint8_t word[{n+1}];memset(word,19,sizeof word);",
                      f"if(laser_at_selection_opener_text(4,(LaserMutSliceU8){{word,{n}}},&end)||end)return 1;",
                      f"for(int k=0;k<{n};k++)if(laser_at_selection_opener_text({token},(LaserMutSliceU8){{word,k}},&end)||end!=-{n})return 1;",
                      f"for(int k=0;k<={n};k++)if(word[k]!=19)return 1;",
                      f"if(laser_at_selection_opener_text({token},(LaserMutSliceU8){{word,{n}}},&end)||end!={n}||word[{n}]!=19||memcmp(word,{c_bytes(name)},{n}))return 1;"])
        fn=f"laser_at_selection_origin_suffix({args},"
        out=suffix(r)
        short=-len(out)
    else:
        k,f=r["mode"],r["facts"]
        name=r["name"].encode()
        lines.extend([f"if(laser_at_selection_origin_kind({f},&id)||id!={r['selected']})return 1;",
                      f"if(laser_at_selection_origin_recipe({k},&id)||id!={recipe(r)})return 1;",
                      "if(laser_at_selection_origin_recipe(3,&id)||id!=UINT32_MAX)return 1;",
                      "if(laser_at_selection_origin_check(0,3,empty,(LaserMutSliceU8){0,0},&end)||end!=-2)return 1;"])
        fn=f"laser_at_selection_origin_check({f},{k},(LaserSliceU8){{(const uint8_t*){c_bytes(name)},{len(name)}}},"
        args=b"\x00".join(x.encode() for x in [r["constructor"],*r["features"]])
        size=len(args)
        lines.extend([f"uint8_t args[{size+1}];memset(args,43,sizeof args);",
                      f"for(uint32_t i=0;i<{size};i++)if(laser_at_selection_origin_arguments({recipe(r)},(LaserMutSliceU8){{args,i}},&end)||end!=-{size})return 1;"])
        for invalid in (0,3,2**32-1,recipe(r)^256,recipe(r)^65536):
            lines.append(f"if(laser_at_selection_origin_arguments({invalid}u,(LaserMutSliceU8){{args,{size}}},&end)||end!=0)return 1;")
        lines.extend([f"for(uint32_t i=0;i<={size};i++)if(args[i]!=43)return 1;",
                      f"if(laser_at_selection_origin_arguments({recipe(r)},(LaserMutSliceU8){{args,{size}}},&end)||end!={size}||args[{size}]!=43||memcmp(args,{c_bytes(args)},{size}))return 1;"])
        out=(r["reason"] or "").encode()
        short=-1
    n=len(out)
    lines.append(f"uint8_t data[{n+1}];")
    if n:
        lines.append(f"for(uint32_t i=0;i<{n};i++){{data[i]=68;if({fn}(LaserMutSliceU8){{data,i}},&end)||end!={short}||data[i]!=68)return 1;}}")
    lines.extend([f"data[{n}]=68;if({fn}(LaserMutSliceU8){{data,{n}}},&end)||end!={n}||data[{n}]!=68||memcmp(data,{c_bytes(out)},{n}))return 1;","}"])
    return lines
