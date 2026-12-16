import json

def lit(s):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in s.encode())+'"'

def xctest(row):
    _,root,base,device,test,output,fault,requests,printed,error=row
    swift=next((r.split('\0',2)[2] for r in requests if r.startswith("write\0")), "")
    steps=requests+[printed]
    lines=["var job: FixedArray[u32,2]=fixed_new()", f"var dst: FixedArray[u8,{max(len(s.encode()) for s in steps)}]=fixed_new()"]
    for i,s in enumerate(steps):
        n=len(s.encode())
        code=fault if i==len(requests) else 0
        lines.append(f"if at_fields_xctest(edit job: job.as_mut_slice(), error: {code}, root: {lit(root)}, base: {lit(base)}, test: {lit(test)}, id: {lit(device)}, swift: {lit(swift) if i==3 else 'b'+chr(34)*2}, report: {lit(output)}, edit dst: dst.as_mut_slice())!={n}: return false")
        if n: lines.append(f"if not dst.as_slice().eq_at(0,{lit(s)}): return false")
    lines.append(f"return job[0]==7 and job[1]=={error}")
    return '\n'.join(lines)

def simulator_cases(rows):
    cases=[]
    if not any(r[0]=="operations" for r in rows): return cases
    ops=next(r[1] for r in rows if r[0]=="operations")
    named=lambda field,action: next(i for i,(f,a,_) in enumerate(ops) if f==field and a==action)
    for i,(field,action,trace) in enumerate(ops):
        assert trace[-1]==i and len(trace)<=2
        before=0
        if len(trace)==2:
            prior=ops[trace[0]]
            assert prior[0]==field
            before=["","set","remove","insert","pending","pop","push"].index(prior[1])
        cases.append(f"return at_fields_schema_prepare(field: {lit(field)}, action: {lit(action)})=={before}")
    for tag,*r in rows:
        if tag=="sample":
            expected="".join(name+chr(int(bool(owned))) for name,owned in r[0])
            cases.append(f"""var buf: Arena[u8]=arena_new(0)
if not at_fields_schema_sample(n: {len(ops)}, paint: {named("Paint.node","move")}, clip: {named("ClipRect.x","set")}, edit buf:): return false
return at_devices_same(a: buf.as_slice(), b: {lit(expected)})""")
        if tag=="notes":
            observed,expected,ok=r
            pair=json.dumps([observed["notes"][0],expected[0]],separators=(',',':'),ensure_ascii=False)
            cases.append(f"return at_fields_notes_compare({lit(pair)})=={str(ok).lower()}")
        if tag=="names":
            all_names,chosen=r
            for i,name in enumerate(chosen):
                want=all_names.index(name) if name in all_names else 4294967295
                cases.append(f"return at_fields_notes_step({i})=={want}")
        if tag=="launch":
            mode,seed,name,device,identifier,trace=r
            trace="\n".join(trace)
            cases.append(f"return at_fields_launch(mode: {mode}, seed: {lit(seed)}, name: {lit(name)}, id: {lit(device)}, identifier: {lit(identifier)}, expected: {lit(trace)})")
        if tag=="product":
            name,timing,counts=r
            temporal=name in ("root-order-only","outlet-stack-order-only","entry-realised-later","entry-content-replaced","entries-swap-nodes")
            if temporal: assert counts==[0]*5
            expected=int(timing is not None)+2*int(temporal)
            lines=["var counts: FixedArray[u32,5]=fixed_new()"]
            lines.extend(f"counts[{i}]={4294967295 if value is None else value}" for i,value in enumerate(counts))
            call=f"at_fields_product(name: {lit(name)}, timing: {str(timing is not None).lower()}, counts: counts.as_slice())"
            if temporal:
                lines += [f"if {call}!={expected}: return false","counts[4]=1"]
                expected+=4
            cases.append("\n".join(lines+[f"return {call}=={expected}"]))
        if tag=="states":
            for i,rev in enumerate(r[0]["revisions"]):
                def item(key): return next((o for o in rev.get(key,[]) if o["node"]==1),{})
                text=item("texts")
                lo=text.get("text_offset",0)
                value=bytes(rev.get("utf8",[])[lo:lo+text.get("text_count",0)]).decode()
                rem="".join(chr(o["table"]) for o in rev.get("removals",[]) if o["key"]==1)
                cat=rev.get("environment",{}).get("contentSize","")
                cases.append(f"""return at_fields_states(step: {i}, flags: {item("nodes").get("flags",0)}, kind: {item("nodes").get("kind",0)}, font: {int(item("fonts").get("size",0))}, light: {item("colours").get("light",0)}, dark: {item("colours").get("dark",0)}, bg_light: {item("paints").get("background_light",0)}, bg_dark: {item("paints").get("background_dark",0)}, text: {lit(value)}, removals: {lit(rem)}, category: {lit(cat)})""")
    return cases
