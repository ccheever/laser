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
    ops=next((r[1] for r in rows if r[0]=="operations"),[])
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
            if r[0]=="pairs":
                _,n,visits,digest,counts=r
                lines=[f"var counts: FixedArray[u64,{n+2}]=fixed_new()"]
                lines.extend(f"counts[{i}]={value}" for i,value in enumerate([visits,digest,*counts]))
                call=f"at_fields_sequences(n: {n}, expected: counts.as_slice())"
                cases.append("\n".join(lines+[f"if not {call}: return false","counts[1]+=1",f"return not {call}"]))
                if n==0:
                    cases.append("""var short: FixedArray[u64,2]=fixed_new()
if at_fields_sequences(n: 0, expected: short.as_slice().take(1)): return false
if at_fields_sequences(n: 4294967295, expected: short.as_slice()): return false
var empty: Arena[u64]=arena_new(0)
if at_fields_for_pairs(n: 1, edit counts: empty, visit: at_fields_visit): return false
for i in 0..<3:
	if not empty.push(0): return false
if at_fields_for_pairs(n: 1, edit counts: empty, visit: at_fields_cancel_visit): return false
if empty.at(0)!=0 or empty.at(2)!=0: return false
var tiny: FixedArray[u64,1]=fixed_new()
if at_fields_visit(first: 0, second: 0, edit log: tiny.as_mut_slice()): return false
return short[0]==0 and short[1]==0""")
                continue
            cases.append('return not at_fields_map(s: b"\\x0a")')
            for cap in [0,6,7,8,9,16,17,18,19,20,27,28,29,30,31,32,46,47]:
                cases.append(f"var buf: Arena[u8]=arena_new(0)\nreturn not at_fields_schema_sample(n: 1, paint: 0, clip: 0, capacity: {cap}, edit buf:)")
            for n,p,c in [(0,0,0),(1,1,0),(1,0,1),(4294967271,0,0)]:
                cases.append(f"var buf: Arena[u8]=arena_new(0)\nreturn not at_fields_schema_sample(n: {n}, paint: {p}, clip: {c}, capacity: 1024, edit buf:)")
            expected="".join(name+chr(int(bool(owned))) for name,owned in r[0])
            cases.append(f"""var buf: Arena[u8]=arena_new(0)
if not at_fields_schema_sample(n: {len(ops)}, paint: {named("Paint.node","move")}, clip: {named("ClipRect.x","set")}, capacity: {len(expected)}, edit buf:): return false
return at_devices_same(a: buf.as_slice(), b: {lit(expected)})""")
        if tag=="notes":
            observed,expected,ok=r[:3]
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
            if r[0]=="fixture":
                fixture=r[1]
                rev=fixture["revisions"][0]
                node=fixture.get("hitSlop",fixture.get("nativeButton",fixture.get("numericIdentifierNode")))
                item=next(x for x in rev["nodes"] if x["node"]==node)
                role=next((x["role"] for x in rev["roles"] if x["node"]==node),0)
                slop=next((x["left"] for x in rev["slops"] if x["node"]==node),0)
                label=next((bytes(rev["utf8"][x["label_offset"]:x["label_offset"]+x["label_count"]]).decode() for x in rev["labels"] if x["node"]==node),"")
                cases.append(f'return at_fields_fixture(name: {lit(fixture["name"])}, node: {node}, kind: {item["kind"]}, role: {role}, slop: {int(slop)}, label: {lit(label)})')
                continue
            if r[0]=="awaited":
                _,names,notes,keys,oks=r
                packed=lambda values: lit("".join(v+"\0" for v in values))
                for key,ok in zip(keys,oks):
                    cases.append(f"return at_fields_awaited(names: {packed(names)}, notes: {packed(notes)}, key: {lit(key)})=={str(ok).lower()}")
                continue
            if r[0]=="map":
                cases.append(f"return at_fields_map(s: {lit(r[1])})=={str(r[2]).lower()}")
                continue
            if r[0]=="identity":
                raw=json.dumps(r[2],separators=(',',':'))
                cases.append(f"return at_fields_identity(raw: {lit(raw)}, seeded: {str(bool(r[1])).lower()})=={str(r[3]).lower()}")
                continue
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

def byte_array(data):
    return 'b"'+''.join(f'\\x{x:02x}' for x in data)+'"'

def array(name,data):
    lines=[f"var {name}: FixedArray[u32,{max(1,len(data))}]=fixed_new()"]
    lines.extend(f"{name}[{i}]={v}" for i,v in enumerate(data))
    return lines

def plan_cases(rows):
    cases=[]
    for tag,*r in rows:
        if tag=="queue":
            source,field,ok=r
            if source in ("plist","links"):
                cases.append(f"return at_fields_product_text(plist: {str(source=='plist').lower()}, data: {lit(field)})=={str(ok).lower()}")
                continue
            cases.append(f"return at_fields_queue(source: {lit(source)}, field: {lit(field)})=={str(ok).lower()}")
        if tag=="plan":
            nodes,bindings,derives,pool,spans,text,tabs,events,blur,press,hints,kinds,submit,completion=r
            lines=array("derives",derives)
            for key,val in (("nodes",nodes),("bindings",bindings),("pool",pool),("spans",spans),
                            ("text",text),("tabs",tabs),("events",events)):
                lines.append(f"let {key}={byte_array(val)}")
            lines.append(f"if at_selection_native_hints(nodes:, bindings:, pool:, spans:, text:, tabs:, blur: {str(blur).lower()}, press: {str(press).lower()})!={str(hints).lower()}: return false")
            args=f"nodes:, bindings:, derives: derives.as_slice().take({len(derives)}), pool:, spans:, text:"
            for name,expected in zip(("Range","Image","Svg"),kinds):
                lines.append(f"if at_selection_native({args}, name: {lit(name)})!={str(expected).lower()}: return false")
            lines.append(f"if at_selection_slider({args}, canvas: false, all_controls: false)!={str(kinds[0]).lower()}: return false")
            lines.append(f"if at_selection_field_submit(nodes:, events:)!={str(submit).lower()}: return false")
            lines.append(f"return at_selection_field_completion(nodes:, events:)=={str(completion).lower()}")
            cases.append("\n".join(lines))
        if tag=="slider":
            name,words,pool,selected,swift=r
            lines=array("words",words)
            lines.append(f"let select=at_selection_select_control(rows: words.as_slice(), pool: {byte_array(pool)}, canvas: false, all_controls: false)")
            lines.append(f"if select!={str(selected).lower()}: return false")
            lines.append(f"var hooks: FixedArray[u8,{max(1,len(swift))}]=fixed_new()")
            lines.append(f"if at_emit_control_hooks(select_control: select, captured_shown: false, canvas_field_events: false, date_picker: false, start: 0, edit dst: hooks.as_mut_slice())!={len(swift)}: return false")
            lines.append(f"return hooks.as_slice().eq_at(0,{lit(swift)})")
            cases.append("\n".join(lines))
    return cases

def probe_cases(rows):
    cases=[]
    if any(r[0]=="swift" for r in rows):
        cases.append('return not at_fields_symbols(tag: 3, text: b"")')
    for tag,*r in rows:
        if tag=="swift":
            index,source,expected=r
            size=len(expected.encode())
            cases.append(f"""var dst: Arena[u8]=arena_new(0)
if not at_devices_allocate(n: {size}, edit storage: dst): return false
if at_fields_swift(tag: {index}, s: {lit(source)}, edit dst: dst.as_mut_slice())!={size}: return false
return dst.as_slice().eq_at(0,{lit(expected)})""")
        if tag=="exit":
            if r[0]=="symbols":
                _,index,text,ok=r
                cases.append(f"return at_fields_symbols(tag: {index}, text: {lit(text)})=={str(ok).lower()}")
                continue
            seed,code,ok=r
            cases.append(f"return at_fields_slider(seed: {str(seed).lower()}, code: {-1 if code is None else code})=={str(ok).lower()}")
        if tag=="keyboard":
            i,success,text,ok=r
            cases.append(f"return at_fields_keyboard(tag: {i}, success: {str(success).lower()}, stdout: {lit(text if not i else '')}, stderr: {lit(text if i else '')})=={str(ok).lower()}")
    return cases

def walk_cases(rows):
    cases=[]
    for tag,*r in rows:
        if tag!="walk": continue
        index,name,requests,turns,completed,steps,gates=r
        raw=json.dumps(steps,separators=(',',':'),ensure_ascii=False)
        cases.append(f"""if not at_fields_limits(tag: {index}, requests: {requests}, turns: {turns}, completed: {completed}): return false
return at_fields_checkpoint(filename: b"completed-519.json", steps: {lit(raw)}, expected: {lit(gates)})""")
    return cases

def diagnostic_cases(rows):
    cases=[]
    if any(r[0]=="traits" for r in rows):
        for bad in ["{", "null", "{}", "[", "1", '"x"']:
            cases.append(f'return not at_fields_traits(seed: b"control", raw: {lit(bad)})')
    for tag,*r in rows:
        if tag=="diagnostic":
            if r[0]=="qualify":
                _,inputs,findings,seed,ok=r
                raw=json.dumps(inputs,separators=(',',':'),ensure_ascii=False)
                result="".join(s+"\n" for s in findings)
                if not result and not seed:
                    cases.append(f'return not at_fields_qualify(raw: {lit(raw)}, expected: b"!", seeded: false, ok: true)')
                cases.append(f"return at_fields_qualify(raw: {lit(raw)}, expected: {lit(result)}, seeded: {str(bool(seed)).lower()}, ok: {str(ok).lower()})")
                continue
            seed,message,fields,ok=r
            raw=json.dumps(fields,separators=(',',':'))
            cases.append(f"return at_devices_diagnostic(s: {lit(raw)}, seed: {lit(seed)}, diagnostic: {lit(message)})=={str(ok).lower()}")
        if tag=="traits":
            seed,fields,ok=r
            raw=json.dumps(fields,separators=(',',':'))
            cases.append(f"return at_fields_traits(seed: {lit(seed)}, raw: {lit(raw)})=={str(ok).lower()}")
    return cases
