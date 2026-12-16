from pathlib import Path


def replay(focus=None):
    tests=[Path("oracle/replay.lsrk").read_text()]
    for i,line in enumerate(Path("oracle/layout.tsv").read_text().splitlines()):
        p,n,c,a,b,e,w,r=line.split()
        tests.append(f"""pub fn test_ses_driver_layout_{i}() -> bool:
	return ses_driver_layout(pair: {p}, count: {n}, comparison: {c}, first: f64_from_bits({a}), other: f64_from_bits({b}), expected: f64_from_bits({e}), within: f64_from_bits({w}))=={r}
""")
    tests.extend(private())
    tests.extend(decisions())
    tests.extend(sessions())
    tests.append(Path("oracle/state_tests.lsrk").read_text())
    tests.append(Path("oracle/stopped.lsrk").read_text())
    for f in sorted(Path("oracle/edges").glob("*.lsrk")):
        if not focus or f.name==focus:tests.append(f.read_text())
    return "\n".join(tests)


def literal(raw):
    return 'b"'+('' if raw=='-' else ''.join('\\x'+raw[i:i+2] for i in range(0,len(raw),2)))+'"'


def array(values):
    code=[f'var v: FixedArray[u32,{max(1,len(values))}]=fixed_new()']
    code.extend(f'v[{j}]={n}' for j,n in enumerate(values))
    return code, f'v.as_slice().take({len(values)})'


def private():
    tests=[]
    for i,line in enumerate(Path("oracle/private.tsv").read_text().splitlines()):
        kind,raw,want,*rest=line.split()
        s=literal(raw)
        if kind=="hint":
            ids=""
            ends=[]
            for r in rest:
                ids+=r.replace("-","")
                ends.append(len(ids)//2)
            body,v=array(ends)
            body.append(f'return ses_driver_hint(target: {s},ids: {literal(ids)},ends: {v})=={want}')
        elif kind=="http":
            n=len(want)//2
            call=f'ses_driver_http(method: b"PATCH",url: b"/",body: {s},edit dst: dst.as_mut_slice()'
            body=[f'var dst: FixedArray[u8,{n}]=fixed_new()',
                  f'if {call}.take_mut({n-1}))!= -1: return false',
                  f'if {call})!={n}: return false',
                  f'return dst.as_slice().eq_at(0,{literal(want)})']
        else:
            body=['var bits: FixedArray[u64,1]=fixed_new()',
                  f'if ses_run_step(tag: 21,previous: 0,press: false,modifiers: false,append: false,success: true,arg: {s},edit bits: bits.as_mut_slice())!={want}: return false',
                  f'return bits[0]=={rest[0]}']
        tests.append(f'pub fn test_ses_driver_{kind}_{i}() -> bool:\n\t'+'\n\t'.join(body)+'\n')
    return tests


def decisions():
    tests=[]
    for t in range(47):
        launch=t in range(2,12) or t in (14,15)
        request=t in (44,45)
        fault=t in range(9,13)
        op=3 if fault else {28:5,31:6,32:7,45:8,44:9}.get(t,10)
        first=3 if fault else {5:1,8:0,2:2}.get(t,4)
        body=[f'var tags: FixedArray[u32,1]=fixed_new()',f'tags[0]={t}',
              f'if ses_driver_launch(tags: tags.as_slice())!={int(launch)}: return false',
              f'if ses_driver_requests(tags: tags.as_slice())!={str(request).lower()}: return false',
              f'if ses_driver_line(tag: {t},launch: true,requests: false)!={first}: return false',
              f'if ses_driver_line(tag: {t},launch: false,requests: false)!={op}: return false',
              f'return ses_driver_line(tag: {t},launch: false,requests: true)=={11 if t in (0,16,35) else op}']
        tests.append(f'pub fn test_ses_driver_tag_{t}() -> bool:\n\t'+'\n\t'.join(body)+'\n')
    def boolean(v): return str(bool(v)).lower()
    for i,(tag,p,press,m,a,ok,expected) in enumerate([
        (0,0,1,0,0,1,3),(0,0,0,0,0,1,10),(0,0,1,1,0,1,10),
        (5,0,0,0,0,1,1),(8,0,0,0,0,1,0),(25,0,0,0,0,1,2),
        (35,0,0,0,0,1,7),(16,0,0,0,1,1,3),(1,0,0,0,0,1,10),
        (0,3,1,0,0,1,5),(0,3,1,0,0,0,11),(16,3,0,0,1,1,4),
        (16,3,0,0,0,1,6),(16,3,0,0,0,0,12),(16,4,0,0,1,0,13),
        (16,4,0,0,1,1,6),(0,5,1,0,0,0,14),(21,8,0,0,0,1,9),
        (35,7,0,0,0,1,9),(16,6,0,0,0,0,14),(35,9,0,0,0,1,10)
    ]):
        tests.append(f'''pub fn test_ses_driver_action_{i}() -> bool:
	var bits: FixedArray[u64,1]=fixed_new()
	return ses_run_step(tag: {tag},previous: {p},press: {boolean(press)},modifiers: {boolean(m)},append: {boolean(a)},success: {boolean(ok)},arg: b"",edit bits: bits.as_mut_slice())=={expected}
''')
    for i,(a,b) in enumerate([(True,True),(True,False),(False,True),(False,False)]):
        tests.append(f'''pub fn test_ses_driver_tree_{i}() -> bool:
	return ses_driver_tree(present: {boolean(a)},found: {boolean(b)})=={0 if a==b else 8 if a else 9}
''')
    for i,(present,n,m,u,b,code) in enumerate([(0,1,"P","/","x",36),(0,1,"G","/","x",34),
            (0,1,"P","!","x",34),(0,1,"P","/","",34),(0,0,"P","/","x",34),
            (0,2,"P","/","x",34),(1,1,"P","/","x",35)]):
        tests.append(f'''pub fn test_ses_driver_request_{i}() -> bool:
	return ses_driver_request(present: {boolean(present)},count: {n},method: b"P",url: b"/",issued_method: b"{m}",issued_url: b"{u}",body: b"{b}")=={code}
''')
    for i,s in enumerate(Path("oracle/messages.txt").read_text().splitlines(),1):
        want=literal(s.encode().hex())
        n=len(s)
        call=f'ses_driver_message(code: {i},a: b"A",b: b"B",c: b"C",d: b"D",e: b"E",edit dst: dst.as_mut_slice()'
        tests.append(f'''pub fn test_ses_driver_msg_{i}() -> bool:
	var dst: FixedArray[u8,{n}]=fixed_new()
	if {call}.take_mut({n-1}))!= -1: return false
	if {call})!={n}: return false
	return dst.as_slice().eq_at(0,{want})
''')
    return tests


def sessions():
    import json
    tests=[]
    for i,line in enumerate(Path("oracle/sessions.jsonl").read_text().splitlines()):
        row=json.loads(line)
        if len(row)==2: continue
        name,title,tags,launch,request,result=row
        body,v=array(tags)
        body.append(f"if ses_driver_launch(tags: {v})!={launch}: return false")
        body.append(f"if ses_driver_requests(tags: {v}.tail({launch}))!={str(request).lower()}: return false")
        body.append(f"var cmds: FixedArray[u64,{len(tags)*2+1}]=fixed_new()")
        body.append(f"let n=ses_driver_schedule(tags: {v},edit commands: cmds.as_mut_slice())")
        cmds=[]
        location=0
        for j,t in enumerate(tags[:launch]):
            if t==5: location=j+1
            elif t==2: cmds.append((2,j))
            elif t!=8:
                assert t in (9,10,11)
                cmds.append((3,j))
        cmds.append((12,location))
        for j,t in enumerate(tags[launch:],launch):
            if request and t in (0,16,35): cmds.append((11,j))
            op={9:3,10:3,11:3,12:3,28:5,31:6,32:7,45:8,44:9}.get(t,10)
            cmds.append((op,j))
        body.append(f"if n!={len(cmds)}: return false")
        for j,(op,k) in enumerate(cmds):
            body.append(f"if cmds[{j}]!={(op<<32)|k}: return false")
        body.append("return true")
        tests.append(f'pub fn test_ses_driver_session_{i}() -> bool:\n\t'+'\n\t'.join(body)+'\n')
    return tests


def focused(name,tests):
    """Select witnesses reaching an implementation, including indirect calls."""
    import re
    from seeds import functions
    source=Path("sources.order").read_text().split()
    assert name in source
    code=functions("\n".join(Path(f).read_text() for f in source)+"\n"+tests)
    reached=set(functions(Path(name).read_text()))
    while True:
        more={n for n,body in code.items() if n not in reached and
              reached.intersection(re.findall(r"\b(ses_\w+)\(",body))}
        if not more:break
        reached.update(more)
    cases=[body for n,body in functions(tests).items() if n in reached or not n.startswith("test_")]
    assert any("pub fn test_" in t for t in cases),name
    return "\n".join(cases)
