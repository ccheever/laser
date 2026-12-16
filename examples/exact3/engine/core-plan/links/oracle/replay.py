"""Generate ordinary K tests. Vector outputs are literals from Rust."""
from pathlib import Path
from collections import defaultdict

def blob(data):
    return 'b"'+''.join(f'\\x{n:02x}' for n in data)+'"'

def boolean(n):
    return {"0":"false","1":"true"}[n]

def words(values, start=0):
    return " and ".join(f"buf[{i}]=={x}" for i,x in enumerate(values,start))

def expression(kind,f):
    if kind=="repeat_trace":
        tag,mask,fail,expected=f
        return f"cp_links_trace(kind: {tag}, mask: {mask}, fault: {fail})=={expected}"
    if kind=="source":
        i,ops,page,sched=f
        return f'cp_links_sources(preset: {i}, operations: {blob(map(int,ops))}, edit dst: buf.as_mut_slice())==0 and buf[3]=={page} and buf[10]=={sched}'
    if kind=="dispatch":
        i,ops,*v=f
        return f'cp_links_sources(preset: {i}, operations: {blob(map(int,ops))}, edit dst: buf.as_mut_slice())==0 and '+words(v)
    if kind in ("state","fixture0","fixture1"):
        data,flags,focus,off,*v=f
        return f'cp_links_state(data: {blob(bytes.fromhex(data))}, flags: {flags}, focusable: {focus}, disabled: {off}, edit dst: buf.as_mut_slice())==0 and '+words(v)
    if kind=="str_length":
        data,status=f
        return f'cp_links_state(data: {blob(bytes.fromhex(data))}, flags: 0, focusable: 1, disabled: 2, edit dst: buf.as_mut_slice())=={status}' + (" and "+words([0,0,0]) if status=="1" else "")
    if kind=="kinds":
        i,rows=f
        return f'cp_links_kinds(first: {i}, expected: {blob(bytes.fromhex(rows))})'
    if kind=="line":
        i,s=f
        return f'cp_links_line(prop: {i}, expected: {blob(s.encode())})'
    if kind=="remove":
        k,t,v=f
        return f'cp_links_remove(key: {blob(bytes.fromhex(k))}, tabbed: {boolean(t)})=={boolean(v)}'
    if kind=="integral":
        x,t,r,_,_=f
        return f'cp_links_fp_class(base_trunc({x}))=={t} and cp_links_fp_class(base_round({x}))=={r}'
    if kind=="publish":
        p,tag,inner,ok,bits,text,operand,*v=f
        return (f'cp_links_operand(outer: {tag}, inner: {inner})=={operand} and '
                f'cp_publish(column: {p}, operand: {operand}, accepted: {boolean(ok)}, bits: {bits}, text: {blob(bytes.fromhex(text))}, edit dst: buf.as_mut_slice())==0 and '+words(v)+
                f' and cp_links_write_trace(p: {p}, outer: {tag}, inner: {inner}, operand: {operand}, reply: {ok}, bits: {bits}, text: {blob(bytes.fromhex(text))}, expected: buf.as_slice())')
    if kind=="needs":
        n,r,layout,window,auth,rc,need=f
        return (f'cp_links_needs_layout(nodes: {n}, regions: {r})=={boolean(layout)} and '
                f'cp_links_needs_columns(windowed: {boolean(window)}, authored: {boolean(auth)}, range_control: {boolean(rc)})=={boolean(need)}')
    if kind=="forest":
        p,first,last,nodes,values=f
        return f'cp_links_walk(parent: {p}, first: {first}, last: {last}, rows: {blob(bytes.fromhex(nodes))}, expected: {blob(bytes.fromhex(values))})'
    if kind=="mask":
        name,n=f
        assert name.isidentifier()
        return f'CP_LINKS_{name}=={n}'
    if kind=="route":
        ok,location,result,calls=f
        return f'cp_links_route_test(ok: {boolean(ok)}, loc: {location}, accepted: {boolean(result)}, calls: {calls})'
    if kind=="held":
        x,y,ok=f
        return f'cp_links_number_test(x: {x}, y: {y})=={boolean(ok)} and cp_links_compare(left: 0, right: 0, a: {x}, b: {y}, x: b"", y: b"", edit cursor: buf.as_mut_slice())=={ok}'
    if kind=="textpair":
        a,b,e=f
        x,y=blob(bytes.fromhex(a)),blob(bytes.fromhex(b))
        return f'cp_links_text_test(left: {x}, right: {y})=={boolean(e)} and cp_links_compare(left: 8, right: 8, a: 0, b: 0, x: {x}, y: {y}, edit cursor: buf.as_mut_slice())=={e}'
    if kind=="border":
        p,w,*v=f
        return f'cp_links_field(decision: 6, rule: 7, id: 65535, payload: {p}, extra: 0, written: {boolean(w)}, edit dst: buf.as_mut_slice())==0 and '+words(v)
    if kind=="selection":
        sel,mask,nodes,has,shape=f
        return f'cp_links_selects_list(selection: {sel}, mask: {mask}, nodes: {blob(bytes.fromhex(nodes))})=={boolean(has)} and cp_links_selected_regions(present: true, selection: {sel}, mask: {mask}, has_list: {boolean(has)})=={shape}'
    if kind=="shape":
        rows,lists,images,col,style,id_,rule,answers,expected=f
        return f'cp_links_shape(rows: {rows}, lists: {boolean(lists)}, images: {boolean(images)}, columns: {boolean(col)}, style: {boolean(style)}, id: {id_}, rule: {rule}, facts: 65535, answers: {answers})=={expected}'
    raise ValueError((kind,f))

def replay(data, group="all"):
    expressions=defaultdict(list)
    families={"links":{"source","dispatch","mask","route","held","textpair"},
              "dispatch":{"repeat_trace"},"catalogue":{"kinds","line","remove"},
              "regions":{"forest","selection","shape","border"},
              "columns":{"str_length","integral","publish","state","fixture0","fixture1","needs"}}
    for row in data.splitlines():
        kind,*f=row.split("\t")
        if group=="all" or kind in families[group]:
            expressions[kind].append(expression(kind,f))
    assert expressions
    body=""
    groups=list(families) if group=="all" else [group]
    for name in groups:
        body+=Path("oracle",name+".lsrk").read_text()+"\n"
    for kind,lines in expressions.items():
        chunk=1 if kind=="str_length" else 8
        for i in range(0,len(lines),chunk):
            body+=f'\npub fn test_cp_links_{kind}_{i}() -> bool:\n'
            if any("buf" in s for s in lines):
                word="u64" if kind in ("held","textpair") else "u32"
                body+=f'\tvar buf: FixedArray[{word}, 11]=fixed_new()\n'
            body+=''.join(f'\tif not ({s}): return false\n' for s in lines[i:i+chunk])
            body+='\treturn true\n'
    return body
