import os, pathlib, subprocess, re
root=pathlib.Path(os.environ["S"])
src=(root/"ce.lsrk").read_text()
mutations=[
 ("ce_trig(raw:, cosine: id==53)","ce_trig(raw:, cosine: id==52)","vec_calls"),
 ("or (id==47 and x-r>=0.5)","or (id==47 and x-r>0.5)","vec_calls"),
 ("if x>65536.0: return CE_ITER","if x>65536.0: return CE_RANGE_ERROR","vec_calls"),
 ("if not ce_js_space(c):","if ce_js_space(c):","vec_calls"),
 ("if not ce_charge(edit f:, n: count+n)", "if ce_charge(edit f:, n: count+n)", "vec_calls"),
 ("parent[15]>=65536","parent[15]>65536","scope"),
 ("mark=mark|0x80000000","mark=mark|0x40000000","marker"),
 ("b+16","b+0","order"),
 ("p.low=56320","p.low=56321","slice"),
 ("return as_i64(ce_length","return 1+as_i64(ce_length","index_split"),
 ("op==96 or op==39","op==96 or op==40","replace"),
 ("amp;","amp!","escape"),
 ("i: cut)>=53","i: cut)>53","numbers"),
 ("return f64_to_bits(x)|sign","return f64_to_bits(x)","vec_rem"),
 ("if c==9: b=116","if c==9: b=117","vec_record"),
 ("if s[v]==3: continue","if s[v]==4: continue","vec_record"),
 ("if fields==CE_BAD","if fields!=CE_BAD","vec_record"),
 ("if desc: return x>y","if desc: return x<y","vec_lists"),
 ("if a==b or (not strict","if a==b or (strict","vec_lists"),
 ("count: z-a","count: z-a+1","vec_lists"),
 ("total=total+f64_from_bits","total=total-f64_from_bits","vec_lists"),
 ("size+=s.read_u32_le(p+1)","size+=1+s.read_u32_le(p+1)","vec_lists"),
 ("as_u64(w.pos)>limit","as_u64(w.pos)>=limit","vec_lists"),
 ("days+719468","days+719469","vec_fmt-en"),
 ("if bits!=0: d.point=d.point+2","d.point=d.point+2","vec_fmt-en"),
 ("hour+11","hour+10","vec_fmt-de"),
 ("magnitude+1-shown","magnitude+2-shown","vec_fmt-en"),
 ("if level>64:","if level>63:","vec_bounds"),
 ("if table!=CE_BAD and arg>=","if table!=0 and table!=CE_BAD and arg>=","vec_wire"),
 ("^0x8000000000000000","^0x0000000000000000","vec_wire"),
 ("if h[v+1]==0:","if h[v+1]==1:","vec_wire"),
 ("operand=1\n","operand=0\n","vec_link"),
]
# Compile only the code reachable by the targeted private-state tests.
# Replay tests use the ordinary shared vector interpreter.
def focused(body,test):
    if test.startswith("vec_"): return body
    parts=re.split(r'(?m)(?=^(?:pub )?fn |^const |^record )',body)
    keep={"test_ce_"+test}
    functions={}
    for part in parts:
        name=re.match(r'(?:pub )?fn (\w+)',part)
        if name: functions[name[1]]=part
    while True:
        before=len(keep)
        for name in list(keep):
            keep.update(set(re.findall(r'\b(\w+)\(',functions[name])).intersection(functions))
        if len(keep)==before: break
    return ''.join(part for part in parts if part not in functions.values() or re.match(r'(?:pub )?fn (\w+)',part)[1] in keep)
for old,new,test in mutations[27:]+mutations[:27]:
    assert old in src,old
    path=root/"fault.lsrk"
    body=src
    if test.startswith("vec_"):
        subprocess.run(["python3","oracle/replay.py",test[4:]],check=True)
        body=(root/"replay.lsrk").read_text()
        if test=="vec_record":
            blocks=body.split("\npub fn test_ce_vec_")
            body="\npub fn test_ce_vec_".join(blocks[:3]+blocks[-2:])
    body=focused(body,test)
    assert old in body,old
    path.write_text(body.replace(old,new,1))
    result=subprocess.run([os.environ["LASER"],"test",path],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(result.stdout[:500])
    assert result.returncode and "FAIL test_ce_"+test.replace("-","_") in result.stdout
    print("refused "+test,old,flush=True)
