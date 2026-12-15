"""Replay classification requests, upstream replies and ordered product failures."""
import json
from pathlib import Path
from roster_tests import c_bytes

COLUMNS=("nodes","bindings","pool","spans","text","scope","pan","answers","providers","metrics","names","catalogue")
TABLES=("jobs","handles","rulings","sites","bc","theme_rows")

def diagnostic_columns(row):
    # The diagnostics group captured the provider answers before the
    # theme, catalogue and bytecode inputs were added. Require one full
    # Rust row with the same input AND answer in every original column.
    expected = (set(COLUMNS) | set(TABLES) | {"tier","canvas","refused"}) - {
        "names","catalogue","bc","theme_rows"}
    if set(row) != expected:
        raise ValueError("incomplete label fixture")
    path = Path(__file__).with_name("vectors.jsonl")
    with path.open() as source:
        match, = (v for v in map(json.loads,source)
                  if "rulings" in v and all(v[k] == x for k,x in row.items()))
    return match


def test_lines(i,r,literal):
    if "bc" not in r:
        r = diagnostic_columns(r)
    n=len(r["jobs"])
    size=len(r["rulings"])
    assert n//3==len(r["answers"])//2 and size==2*len(r["refused"])
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
    for k in COLUMNS:
        lines.append(f"\tlet {k}={literal(r[k])}")
    for k in TABLES:
        blob=b"".join(x.to_bytes(4,"little") for x in r[k])
        lines.extend([f"\tvar {k}: FixedArray[u32, {max(1,len(r[k]))}]=fixed_new()",
            f"\tif not at_test_words(raw: {literal(blob.hex())}, edit words: {k}.as_mut_slice()): return false"])
    lines.extend([f"\tvar flags: FixedArray[u8, {n//3+1}]=fixed_new()",
        f"\tflags[{n//3}]=77",
        f"\tif at_selection_style_catalogue(bindings:, jobs: jobs.as_slice().take({n}), edit dst: flags.as_mut_slice())!={n//3}: return false",
        f"\tif flags[{n//3}]!=77 or base_compare(a: flags.as_slice().take({n//3}), b: catalogue)!=0: return false"])
    names=len(r["metrics"])//2
    size_rows=len(r["theme_rows"])
    lines.extend([f"\tvar words: FixedArray[u8, {names+1}]=fixed_new()",
        f"\twords[{names}]=77",
        f"\tif at_selection_theme_words(spans:, text:, rows: theme_rows.as_slice().take({size_rows}), edit dst: words.as_mut_slice())!={names}: return false",
        f"\tif words[{names}]!=77 or base_compare(a: words.as_slice().take({names}), b: metrics)!=0: return false"])
    work=len(r['bc'])
    values=2*(work+len(r['pool'])//2)+8
    text=len(r["names"])//2
    lines.extend([f"\tvar seen: FixedArray[u32, {work}]=fixed_new()",
        f"\tvar vals: FixedArray[u64, {values}]=fixed_new()",
        f"\tvar bytes: FixedArray[u8, {max(1,text)}]=fixed_new()",
        f"\tvar policies: FixedArray[u8, {n//3+1}]=fixed_new()",
        f"\tpolicies[{n//3}]=78",
        f"\tif at_selection_presentation_flags(p: bc.as_slice(), names:, pool:, jobs: jobs.as_slice().take({n}), catalogue: flags.as_slice().take({n//3}), edit work: seen.as_mut_slice(), edit values: vals.as_mut_slice(), edit text: bytes.as_mut_slice(), edit dst: policies.as_mut_slice())!={n//3}: return false",
        f"\tif policies[{n//3}]!=78 or not policies.as_slice().eq_at(0,providers): return false"])
    sl=len(r["sites"])
    b=len(r["bindings"])//24
    lines.extend([f"\tvar facts: FixedArray[u32, {sl+15*b}]=fixed_new()",
        f"\tvar view: FixedArray[u32, {8+4*b}]=fixed_new()",
        f"\tvar packed: FixedArray[u32, {max(1,b)}]=fixed_new()",
        f"\tvar walk: FixedArray[u32, {2*sl+4}]=fixed_new()",
        f"\tvar verdict: FixedArray[u8, {n//3+1}]=fixed_new()",
        f"\tverdict[{n//3}]=86",
        f"\tif at_selection_stamp_answers(nodes:, bindings:, pool:, spans:, text:, sites: sites.as_slice(), jobs: jobs.as_slice().take({n}), providers:, metrics: words.as_slice().take({names}), edit facts: facts.as_mut_slice(), edit view: view.as_mut_slice(), edit packed: packed.as_mut_slice(), edit walk: walk.as_mut_slice(), edit dst: verdict.as_mut_slice())!={n//3}: return false",
        f"\tif verdict[{n//3}]!=86 or not verdict.as_slice().eq_at(0,answers): return false"])
    lines.extend([f"\tvar requests: FixedArray[u32, {n+1}]=fixed_new()",
        f"\tvar dst: FixedArray[u32, {size+1}]=fixed_new()",
        f"\trequests[{n}]=92",f"\tdst[{size}]=71",
        f"\tif at_selection_style_requests(nodes:, bindings:, scope:, pan:, edit dst: requests.as_mut_slice())!={n}: return false",
        f"\tfor j in 0..<{n}:",
        "\t\tif requests[j]!=jobs[j]: return false",
        f"\tif at_selection_style_rows(nodes:, bindings:, pool:, spans:, text:, scope:, pan:, carried: answers, requests: requests.as_slice().take({n}), handles: handles.as_slice().take({len(r['handles'])}), tier: {str(r['tier']).lower()}, canvas: {str(r['canvas']).lower()}, edit dst: dst.as_mut_slice())!={size}: return false",
        f"\tfor j in 0..<{size}:",
        "\t\tif dst[j]!=rulings[j]: return false",
        f"\treturn requests[{n}]==92 and dst[{size}]==71\n"])
    return "\n".join(lines)

def check_projection(r):
    # A private invariant of the reusable core-plan view. Do not
    # compare unused padding or expose these words as product output.
    sites=r["sites"]
    bindings,nodes,pool,spans=[bytes.fromhex(r[k]) for k in ("bindings","nodes","pool","spans")]
    count=len(bindings)//12
    lines=[f"if(facts[2]!={count}||facts[3]!={len(sites)})return 1;"]
    def u32(data,at):
        return int.from_bytes(data[at:at+4],"little")
    parents={sites[sites[h+1]+k*stride] for h,stride in ((0,10),(6,3),(10,3),(14,3))
             for k in range(sites[h])}
    for i in range(sites[0]):
        start=sites[1]+10*i
        for col,value in [(3,u32(nodes,33*i+13)),(4,u32(nodes,33*i+17)),
                          (6,u32(nodes,33*i+25)),(7,int(i in parents))]:
            lines.append(f"if(facts[{start+col}]!={value}u)return 1;")
    for i in range(count):
        start=len(sites)+15*i
        at=12*i
        off=u32(bindings,at+3)
        body=pool[off:off+u32(bindings,at+7)]
        key=(bindings[at]<<16)+int.from_bytes(bindings[at+1:at+3],"little")
        literal=0xffffffff
        lo=hi=0
        if len(body)==6 and body[0]==2 and body[-1]==40:
            literal=u32(body,1)
            lo=u32(spans,8*literal)
            hi=lo+u32(spans,8*literal+4)
        for col,value in [(0,key),(1,literal),(4,lo),(5,hi)]:
            lines.append(f"if(facts[{start+col}]!={value}u)return 1;")
        if key!=65656 or literal==0xffffffff:
            lines.append(f"if(facts[{start+3}]!=0)return 1;")
    return lines


def comparison(r):
    n=len(r["jobs"])
    size=len(r["rulings"])
    h=len(r["handles"])
    lines=["{"]
    for k in COLUMNS:
        raw=bytes.fromhex(r[k])
        lines.append(f"LaserSliceU8 {k}={{(const uint8_t*){c_bytes(raw)},{len(raw)}}};")
    for k in TABLES:
        lines.append("static const uint32_t "+k+"[]={"+(",".join(f"{v}u" for v in r[k]) or '0')+"};")
    lines.extend([f"uint32_t req[{n+1}],out[{size+1}];",f"req[{n}]=92;out[{size}]=71;"])
    names=len(r["metrics"])//2
    size_rows=len(r["theme_rows"])
    lines.append(f"uint8_t words[{names+1}];words[{names}]=77;")
    def theme(expect="UINT32_MAX",loan=names,count=size_rows):
        return (f"if(laser_at_selection_theme_words(spans,text,(LaserSliceU32){{theme_rows,{count}}},"
                f"(LaserMutSliceU8){{words,{loan}}},&id)||id!={expect})return 1;")
    if names:
        lines.extend([theme(loan=names-1),"spans.len--;"+theme()+"spans.len++;"])
    if size_rows:
        lines.append(theme(count=size_rows-1))
    lines.extend([theme(names),f"if(words[{names}]!=77||memcmp(words,metrics.ptr,{names}))return 1;",
                  "metrics.ptr=words;"])
    def jobs(expect="UINT32_MAX",cap=n):
        return f"if(laser_at_selection_style_requests(nodes,bindings,scope,pan,(LaserMutSliceU32){{req,{cap}}},&id)||id!={expect})return 1;"
    def call(expect="UINT32_MAX",count=n,hsize=h,cap=size):
        return (f"if(laser_at_selection_style_rows(nodes,bindings,pool,spans,text,scope,pan,answers,"
                f"(LaserSliceU32){{req,{count}}},(LaserSliceU32){{handles,{hsize}}},"
                f"{int(r['tier'])},{int(r['canvas'])},(LaserMutSliceU32){{out,{cap}}},&id)||id!={expect})return 1;")
    sl=len(r["sites"])
    b=len(r["bindings"])//24
    lines.append(f"uint32_t facts[{sl+15*b}],view[{8+4*b}],packed[{max(1,b)}],walk[{2*sl+4}];uint8_t verdict[{n//3+1}];verdict[{n//3}]=86;")
    def verdict(expect="UINT32_MAX",jobs=n,cap=n//3,facts=sl+15*b,view=8+4*b,packed=b,walk=2*sl+4):
        return (f"if(laser_at_selection_stamp_answers(nodes,bindings,pool,spans,text,(LaserSliceU32){{sites,{sl}}},(LaserSliceU32){{req,{jobs}}},"
                f"providers,metrics,(LaserMutSliceU32){{facts,{facts}}},(LaserMutSliceU32){{view,{view}}},(LaserMutSliceU32){{packed,{packed}}},"
                f"(LaserMutSliceU32){{walk,{walk}}},(LaserMutSliceU8){{verdict,{cap}}},&id)||id!={expect})return 1;")
    if n:
        lines.append(jobs(cap=n-1))
    lines.append(jobs(n))
    lines.append(f"if(req[{n}]!=92||memcmp(req,jobs,{n}*4))return 1;")
    work=len(r["bc"])
    values=2*(work+len(r["pool"])//2)+8
    text=len(r["names"])//2
    lines.append(f"uint32_t seen[{work}];uint64_t vals[{values}];uint8_t bytes[{text+1}],policies[{n//3+1}];policies[{n//3}]=78;")
    lines.append(f"uint8_t group[{n//3+1}];group[{n//3}]=77;")
    def scene(expect="UINT32_MAX",count=n,cap=n//3):
        return (f"if(laser_at_selection_style_catalogue(bindings,(LaserSliceU32){{req,{count}}},"
                f"(LaserMutSliceU8){{group,{cap}}},&id)||id!={expect})return 1;")
    if n:
        lines.extend([scene(count=n-1),scene(cap=n//3-1),
                      "uint32_t first=req[1];req[1]=bindings.len/12;"+scene()+"req[1]=first;",
                      "uint8_t invalid[12]={1,0,1};uint32_t item[3]={0};"
                      "if(laser_at_selection_style_catalogue((LaserSliceU8){invalid,12},(LaserSliceU32){item,3},"
                      "(LaserMutSliceU8){group,1},&id)||id!=UINT32_MAX)return 1;"])
    lines.extend([scene(n//3),f"if(group[{n//3}]!=77||memcmp(group,catalogue.ptr,{n//3}))return 1;",
                  "catalogue.ptr=group;"])
    def policy(expect="UINT32_MAX",count=n,room=n//3,ws=work,vs=values,ts=text):
        return (f"if(laser_at_selection_presentation_flags((LaserSliceU32){{bc,{work}}},names,pool,(LaserSliceU32){{req,{count}}},catalogue,"
                f"(LaserMutSliceU32){{seen,{ws}}},(LaserMutSliceU64){{vals,{vs}}},(LaserMutSliceU8){{bytes,{ts}}},"
                f"(LaserMutSliceU8){{policies,{room}}},&id)||id!={expect})return 1;")
    if n:
        lines.extend([policy(room=n//3-1),policy(count=n-1),policy(ws=work-1),policy(vs=0),
                      "catalogue.len--;"+policy()+"catalogue.len++;",
                      "uint32_t old=req[1];req[1]=bindings.len/12;"+policy()+"req[1]=old;"])
        if text:lines.append(policy(ts=text-1))
    lines.extend([policy(n//3),f"if(policies[{n//3}]!=78||memcmp(policies,providers.ptr,{n//3}))return 1;"])
    if n:
        # A slice may fit the first node but be too short for a later
        # one. Use the exact largest requested row, not all bindings.
        nodes=bytes.fromhex(r["nodes"])
        largest=max(int.from_bytes(nodes[33*i+17:33*i+21],"little") for i in r["jobs"][::3])
        assert 0<largest<=b
        lines.extend(["uint32_t site0=req[0];req[0]=sites[0];"+verdict()+"req[0]=site0;",
                      "uint32_t at0=req[1];req[1]=bindings.len/12;"+verdict()+"req[1]=at0;",
                      verdict(view=8+4*largest-1),verdict(packed=largest-1),
                      verdict(n//3,view=8+4*largest,packed=largest),
                      f"if(memcmp(verdict,answers.ptr,{n//3}))return 1;"])
        lines.extend([verdict(cap=n//3-1),verdict(jobs=n-1),verdict(facts=sl-1),
                      verdict(facts=sl+15*b-1),verdict(view=7),verdict(packed=0),
                      "providers.len--;"+verdict()+"providers.len++;"])
        if r["metrics"]:
            lines.append("metrics.len--;"+verdict()+"metrics.len++;")
        if any((q&2)==0 and int.from_bytes(bytes.fromhex(r["bindings"])[j*12+1:j*12+3],"little")==201
               for j,q in zip(r["jobs"][1::3],r["jobs"][2::3])):
            lines.append(verdict(walk=0))
    # In the current catalogue, basic and scene support already accept
    # every heading row. Check the independent provider contract with
    # each possible mask on a copy of the first job. No synthetic reply
    # is counted as an upstream Rust vector.
    if n==9 and b==4 and not r["tier"] and not r["canvas"]:
        wire=bytes.fromhex(r["bindings"])
        if [wire[12*i:12*i+3] for i in [0,2,3]]==[bytes([1,i,0]) for i in [64,65,69]]:
            assert r["jobs"][:3]==[0,0,0] and wire[12]==0 and wire[13] in [30,31]
            heading=wire[13]==30
            lines.extend(["{ LaserSliceU8 saved=providers;",
                          "for(uint8_t mask=0;mask<32;mask++){",
                          "providers=(LaserSliceU8){&mask,1};",
                          verdict(1,jobs=3,cap=1),
                          f"if(verdict[0]!=((mask & {15 if heading else 13})!=0))return 1;",
                          "} providers=saved; }"])
    # These are caller-owned, reusable loans. Results cannot depend
    # on zeroed memory or the order of the preceding rejection probes.
    lines.extend(["memset(facts,0x5a,sizeof facts);memset(view,0x5a,sizeof view);"
                  "memset(packed,0x5a,sizeof packed);memset(walk,0x5a,sizeof walk);",
                  verdict(n//3),f"if(verdict[{n//3}]!=86||memcmp(verdict,answers.ptr,{n//3}))return 1;"])
    if not r["tier"] and not r["canvas"]:
        lines.extend(check_projection(r))
    if r["scope"]:
        for k in ["scope","pan"]:
            lines.append(k+".len--;"+jobs()+call()+k+".len++;")
    if n:
        lines.extend([call(count=n-1),call(count=n-3),
            "uint32_t site=req[0];req[0]=UINT32_MAX;"+call()+"req[0]=site;",
            "uint32_t binding=req[1];req[1]=bindings.len/12;"+call()+"req[1]=binding;"])
    if h:
        lines.append(call(hsize=h-1))
    if size:
        lines.append(call(cap=size-1))
    lines.extend([call(size),f"if(out[{size}]!=71||memcmp(out,rulings,{size}*4))return 1;","}"])
    return lines

def boundaries():
    # Supply stamp replies explicitly so redundant positive decisions in
    # the production catalogue cannot hide a fault in the later policy.
    return r"""
{
    /* A zero-length role can start beyond the first 24 address
       bits. Reading length from the preceding byte changes zero. */
    static uint8_t far_text[16777217];
    far_text[0]='x';far_text[1]='5';
    uint32_t index[]={0,1,1,1,16777216,0},row[]={0,1,2,2,0};
    uint8_t words[3];
    LaserSliceU8 strings={(const uint8_t*)index,24},values={far_text,16777217};
    LaserSliceU32 rows={row,5};
    LaserMutSliceU8 destination={words,3};
    if(laser_at_selection_theme_words(strings,values,rows,destination,&id)||id!=3||words[0]!=1)return 1;
    row[3]=6;
    if(laser_at_selection_theme_words(strings,values,rows,destination,&id)||id!=3||words[0])return 1;
    row[3]=0;
    const char *malformed[]={"wrong-dark(#000000,#ffffff)","light-dark(#000000,#ffffff!"};
    for(int i=0;i<2;i++){
        index[3]=(uint32_t)strlen(malformed[i]);
        memcpy(far_text+1,malformed[i],index[3]);
        if(laser_at_selection_theme_words(strings,values,rows,destination,&id)||id!=3||words[0])return 1;
    }
}
{
    uint8_t nodes[33*32]={0},scope[32]={0},pan[32]={0},binding[12]={1,174,0,0,0,0,0,6};
    uint8_t code[6]={2,0,0,0,0,40},spans[8]={0,0,0,0,4},reply[1]={0};
    LaserSliceU8 body={code,6},refs={spans,8},text={(const uint8_t*)"text",4};
    LaserSliceU8 b={binding,12},sites={nodes,66},mask={scope,2},flags={pan,2},answer={reply,1};
    uint32_t req[3]={1,0,0},handles[6]={8,75,15,76,91,75},out[8];
    LaserSliceU32 jobs={req,3},none={handles,0};
    LaserMutSliceU32 dst={out,2};
    nodes[33+17]=1;
    /* Put a refused row first. Even a cursor that fails to advance
       hits the bounded destination, before it sees any carried rows. */
    if(laser_at_selection_style_rows(sites,b,body,refs,text,mask,flags,answer,jobs,none,0,0,dst,&id)
       || id!=2 || out[0]!=1 || out[1]!=174)return 1;
    reply[0]=1;
    if(laser_at_selection_style_rows(sites,b,body,refs,text,mask,flags,answer,jobs,none,0,1,dst,&id)
       || id!=2 || out[0]!=1 || out[1]!=174)return 1;
    reply[0]=0;binding[1]=60;pan[1]=1;
    if(laser_at_selection_style_rows(sites,b,body,refs,text,mask,flags,answer,jobs,none,0,0,dst,&id)||id)return 1;
    binding[1]=87;pan[1]=0;nodes[33]=5;
    if(laser_at_selection_style_rows(sites,b,body,refs,text,mask,flags,answer,jobs,none,0,0,dst,&id)||id)return 1;
    none.len=4;dst.len=4;
    if(laser_at_selection_style_rows(sites,b,body,refs,text,mask,flags,answer,jobs,none,0,0,dst,&id)
       ||id!=4||out[0]!=8||out[1]!=65611||out[2]!=15||out[3]!=65612)return 1;
    uint32_t seen[3]={99,99,99};
    if(laser_at_selection_style_requests((LaserSliceU8){nodes,sizeof(nodes)},b,
        (LaserSliceU8){scope,32},(LaserSliceU8){pan,32},(LaserMutSliceU32){seen,3},&id)
        ||id!=3||seen[0]!=1||seen[1]||seen[2])return 1;
    /* A property with the same numeric ID as a gradient is inert.
       An active background in the second binding still counts. */
    uint8_t pair[24]={0,141,0,0,0,0,0,6,0,0,0,0,1,141,0,0,0,0,0,6};
    LaserSliceU8 no={pair,0};
    if(laser_at_selection_native_hints(no,(LaserSliceU8){pair,12},body,refs,text,no,0,0,&got)||got)return 1;
    if(laser_at_selection_native_hints(no,(LaserSliceU8){pair,24},body,refs,text,no,0,0,&got)||!got)return 1;
}
"""


def label_test(i,r,literal):
    data=r["label"].encode()
    n=len(data)
    return f"""pub fn test_at_selection_{i}() -> bool:
	facets fuel
	var slot: FixedArray[u32, 2]=fixed_new()
	var word: FixedArray[u8, {n+1}]=fixed_new()
	slot[0]=712
	slot[1]=789
	word[{n}]=83
	if at_selection_style_label(id: {r['label_id']}, edit slot: slot.as_mut_slice(), edit dst: word.as_mut_slice().take_mut({n-1}))!=-{n}: return false
	if slot[0]!=712: return false
	if at_selection_style_label(id: {r['label_id']}, edit slot: slot.as_mut_slice(), edit dst: word.as_mut_slice().take_mut({n}))!={n}: return false
	return slot[0]=={r['slot']} and slot[1]==789 and word[{n}]==83 and word.as_slice().eq_at(0,{literal(data.hex())})
"""


def label_comparison(r):
    data=r["label"].encode()
    n=len(data)
    code=r["label_id"]
    return [f"uint32_t slot[]={{712,789}};uint8_t dst[{n+1}];memset(dst,83,sizeof dst);",
            "LaserMutSliceU32 result={slot,1};",
            f"LaserMutSliceU8 output={{dst,{n}}};",
            "uint32_t invalid[]={256,65535,65537,65610,65613,UINT32_MAX};",
            "for(int k=0;k<6;k++)if(laser_at_selection_style_label(invalid[k],result,output,&end)||end)return 1;",
            f"if(laser_at_selection_style_label({code},(LaserMutSliceU32){{slot,0}},output,&end)||end)return 1;",
            f"for(int k=0;k<{n};k++)if(laser_at_selection_style_label({code},result,(LaserMutSliceU8){{dst,k}},&end)||end!=-{n})return 1;",
            f"for(int k=0;k<={n};k++)if(dst[k]!=83)return 1;",
            f"if(slot[0]!=712||laser_at_selection_style_label({code},result,output,&end)||end!={n})return 1;",
            f"if(slot[0]!={r['slot']}||slot[1]!=789||memcmp(dst,{c_bytes(data)},{n})||dst[{n}]!=83)return 1;"]


def stamp_edges():
    # Three nodes in a chain. Bindings start at 0, 1 and 3 so adding a
    # local ordinal to the row start cannot be confused with subtracting.
    # Substituted masks are protocol checks, separate from the Rust corpus.
    lines = [r"""
{
    uint8_t nodes[99]={0}, bindings[60]={0}, code[]={2,0,0,0,0,40,2,1,0,0,0,40,2,2,0,0,0,40};
    uint32_t sites[56]={3,26}, facts[56+75], view[16], packed[2], walk[32], job[]={2,3,0};
    uint32_t ends[]={0,4,4,4,8,10};
    uint8_t text[]="textnonebreak-word", provider=0, metrics[3]={0}, result[2]={91,93};
    for(int j=0;j<3;j++){
        sites[26+10*j]=j ? (uint32_t)(j-1) : UINT32_MAX;
        sites[27+10*j]=UINT32_MAX;
        nodes[33*j+13]=(uint8_t)(j==2 ? 3 : j);
        nodes[33*j+17]=(j==0 ? 1 : 2);
    }
    for(int j=0;j<5;j++){
        bindings[12*j]=1;
        bindings[12*j+1]=87;
        bindings[12*j+7]=6;
    }
    sites[48]=nodes[66]=1;
    bindings[37]=201;
    /* Only the current annotations count. Old marks cannot stamp a leaf. */
    sites[53]=1;
"""]
    def check(value, stack=32):
        lines.append(f"""
    if(laser_at_selection_stamp_answers(
        (LaserSliceU8){{nodes,99}},(LaserSliceU8){{bindings,60}},(LaserSliceU8){{code,18}},
        (LaserSliceU8){{(const uint8_t*)ends,24}},(LaserSliceU8){{text,18}},
        (LaserSliceU32){{sites,56}},(LaserSliceU32){{job,3}},(LaserSliceU8){{&provider,1}},
        (LaserSliceU8){{metrics,3}},(LaserMutSliceU32){{facts,131}},(LaserMutSliceU32){{view,16}},
        (LaserMutSliceU32){{packed,2}},(LaserMutSliceU32){{walk,{stack}}},
        (LaserMutSliceU8){{result,1}},&id)||id!=1||result[0]!={value}||result[1]!=93)return 1;""")
    check(1)
    lines.append("sites[38]=nodes[33]=8;")
    check(0)
    lines.append("sites[38]=nodes[33]=0;bindings[25]=174;")
    check(0)
    # Move the parent's first binding away from the value of the
    # preceding node's child mark. Keep the selected second row.
    lines.append("nodes[17]=2;nodes[46]=2;nodes[50]=1;")
    check(0)
    lines.append("nodes[17]=1;nodes[46]=1;nodes[50]=2;")
    lines.append("bindings[25]=87;job[2]=2;")
    check(0,0)
    lines.append("job[2]=0;bindings[37]=87;bindings[39]=12;bindings[47]=1;")
    for mask in range(4):
        lines.append(f"metrics[2]={mask};")
        check(int(not (mask & 1)),0)
    lines.append("bindings[37]=153;bindings[47]=0;")
    for mask in range(4):
        lines.append(f"metrics[2]={mask};")
        check(int(bool(mask & 2)),0)
    lines.append("provider=2;metrics[2]=0;bindings[48]=0;bindings[49]=30;")
    check(1,0)
    lines.append("bindings[49]=31;")
    check(0,0)
    lines.append("}")
    return "\n".join(lines)
