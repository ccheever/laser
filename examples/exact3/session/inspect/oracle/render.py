import json
from pathlib import Path


def lit(s):
    return 'b"'+''.join('\\x%02x' % c for c in s.encode())+'"'


def replay(focus=None):
    cases=[]
    # The schema ships tests in its implementation modules. Keep these two
    # bodies in the replay so the session root counts and runs them on Wasm.
    for name in ("common","rows"):
        code=Path("engine_style/schema",name+".lsrk").read_text()
        head,body=code.split("@export_abi\nfn test_sc_")
        assert Path("schema",name+".lsrk").read_text()==head.rstrip()+"\n"
        cases.append("pub fn test_ses_inspect_sc_"+body)
    for i,(s,lookup,provenance) in enumerate(json.loads(Path("oracle/positions.json").read_text())):
        case=f"pub fn test_ses_inspect_place_{i}() -> bool:\n"
        for fn,p in (("lookup",lookup),("provenance",provenance)):
            case+=f"\tlet {fn}=ses_{fn}({lit(s)})\n"
            case+="\tif "+" or ".join(f"{fn}.{k}!={v}" for k,v in zip(("kind","file","line","col"),p))+": return false\n"
        cases.append(case+"\treturn true\n")
    for i,row in enumerate(Path("oracle/properties.jsonl").read_text().splitlines()):
        name,error=json.loads(row)
        case=f"pub fn test_ses_inspect_property_{i}() -> bool:\n"
        call=f"ses_inspect_property(property: {lit(name)})"
        if error:
            case+=written(call,error)
        else:
            case+="\tvar buf: FixedArray[u8, 1]=fixed_new()\n"
            case+=f"\treturn {call[:-1]}, edit dst: buf.as_mut_slice())==0\n"
        cases.append(case)
    cases.extend(linked_cases())
    cases.append(Path("oracle/state.lsrk").read_text())
    for p in sorted(Path("oracle").glob("test*.lsrk")): cases.append(p.read_text())
    for p in sorted(Path("oracle/edges").glob("*.lsrk")):
        if focus is None or p.stem==focus: cases.append(p.read_text())
    return "\n".join(cases)


def boolean(v):
    return "true" if v else "false"


def written(call, expected):
    size=len(expected.encode())
    name=call[:-1]+("" if call.endswith("()") else ", ")+"edit dst: buf.as_mut_slice().take_mut("
    return (f"\tvar buf: FixedArray[u8, {size+1}]=fixed_new()\n"
            f"\tif {name}{size-1}))!=-1: return false\n"
            f"\tif {name}{size}))!={size}: return false\n"
            f"\treturn buf.as_slice().eq_at(0,{lit(expected)})\n")


def linked_cases():
    for i,row in enumerate(Path("oracle/vectors.jsonl").read_text().splitlines()):
        kind,*args=json.loads(row)
        case=f"pub fn test_ses_inspect_{kind}_{i}() -> bool:\n"
        if kind=="target":
            h,t,p,tag,x,y,err=args
            case+=f'\tlet q=ses_select(host: {lit(h or "")}, target: {lit(t or "")}, point: {lit(p or "")}, named: {boolean(t!=None)}, pointed: {boolean(p!=None)})\n'
            case+=f"\tif q.tag!={tag} or q.x!={x} or q.y!={y}: return false\n"
            case+=written("ses_inspect_target_error(tag: q.tag)",err) if err else "\treturn true\n"
        elif kind=="describe":
            tag,reason,node,label,file,start,end,revision,after,presented,answer=args
            case+=written(f'ses_inspect_describe(tag: {tag}, reason: {reason}, node: {node}, has_id: {boolean(label!=None)}, label: {lit(label or "")}, file: {lit(file)}, start: {start}, end: {end}, revision: {lit(revision)}, after: {lit(after)}, presented: {presented})',answer)
        elif kind=="located":
            data,answer=args
            raw='b"'+''.join('\\x%02x'%b for b in data)+'"'
            case+=written(f'ses_inspect_located(file: b"badge.contract", line: 1, col: 2, end_line: 3, end_col: 4, nodes: {raw})',answer)
        elif kind=="ios":
            host,is_ios=args
            case+=f'\treturn (ses_inspect_family({lit(host or "")})==1)=={boolean(is_ios)}\n'
        elif kind=="style":
            data,answer=args
            raw='b"'+''.join('\\x%02x'%b for b in data)+'"'
            call=f"ses_style_read(src: {raw})"
            if "Err" in answer:
                error=answer["Err"]
                code=-3 if "range" in error else -4
                case+="\tvar scratch: FixedArray[u8, 1024]=fixed_new()\n"
                case+=f"\tif {call[:-1]}, edit dst: scratch.as_mut_slice())!={code}: return false\n"
                case+=written(f"ses_inspect_trace_error(status: {code})",error)
            elif answer["Ok"]:
                case+=written(call,answer["Ok"])
            else:
                case+="\tvar empty: FixedArray[u8, 1]=fixed_new()\n"
                case+=f"\treturn {call[:-1]}, edit dst: empty.as_mut_slice())==0\n"
        elif kind=="board":
            verb,action,id,text,op,inp,bounded,live,refreshes,wait,error=args
            case+=f"\tlet b=ses_inspect_studio(verb: {lit(verb)}, action: {lit(action)}, id: {boolean(id)}, text: {boolean(text)}, has_live: {boolean(id)}, has_refreshes: {boolean(text)}, live: 8, refreshes: 0, wait_ms: {18446744073709551615 if id else 0})\n"
            case+=f"\tif b.op!={op} or b.input!={inp} or b.bounded!={bounded} or b.live!={live} or b.refreshes!={refreshes} or b.wait_ms!={wait}: return false\n"
            case+=written("ses_inspect_board_error()",error) if error else "\treturn true\n"
        else:
            raise ValueError(kind)
        yield case
