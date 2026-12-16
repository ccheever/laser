"""Render Rust observations. This module also runs in the lead's combined build."""
import json
from pathlib import Path


def flag(x):
    return str(bool(x)).lower()


def case(kind, xs):
    if kind == "between":
        at, tag, slot, arrival, src, call, change = xs
        yield f"let e=ses_between_new(turn: {at}, tag: {tag}, op: {slot}, arrival: {7 if arrival or tag!=1 else 0}, change: {8 if change is not None or tag!=0 else 0}, source: {9 if src is not None or tag!=0 else 0})"
        yield f"if e.turn!={at} or e.tag!={tag} or e.payload!={slot if call else 0}: return false"
        yield f"if e.arrival!={7 if arrival else 0} or e.edit!={8 if change is not None else 0} or e.source!={9 if src is not None else 0}: return false"
        if src is not None:
            yield f"let s=ses_history_source(argument: {flag(src)}, payload: {slot})"
            yield f"if s.tag!={src} or s.payload!={slot}: return false"
        yield f"let raw=SesBetween(turn: {at}, tag: {tag}, payload: {slot}, arrival: 7, edit: 8, source: 9)"
        yield f"if ses_between_call(raw)!={slot if call else 0} or ses_between_edit(raw)!={8 if tag==0 else 0}: return false"
        yield f"return ses_between_call(e)=={slot if call else 0} and ses_between_edit(e)=={8 if change is not None else 0}"
    elif kind=="message":
        tag,n,a,b,c,want=xs
        size=len(want.encode())
        yield f"var result_bytes: FixedArray[u8,{size}]=fixed_new()"
        yield f"let n=ses_history_message(kind: {tag},value: {n},generation: 0,a: {literal(a)},b: {literal(b)},c: {literal(c)},edit dst: result_bytes.as_mut_slice())"
        yield f"return n=={size} and result_bytes.as_slice().eq_at(0,{literal(want)})"
    elif kind=="find":
        target,err = xs
        assert err.startswith("no node has test ID")
        yield "var nodes: FixedArray[u32,1]=fixed_new()"
        yield "let r=ses_history_find(edit nodes: nodes.as_mut_slice(),rank: 0,response: 1,node: 8)"
        yield "return r.tag==1 and r.payload==0 and nodes[0]==0"
    elif kind=="layout":
        target,node,d,frame,covered,base,result = xs
        expected = 0
        if "Err" in result:
            e=result["Err"]
            expected=next(v for k,v in [("no layout box",4),("covered",5),("no reported text baseline",6),("unknown layout",7)] if k in e)
        yield "var nodes: FixedArray[u32,2]=fixed_new()"
        yield f"let r=ses_history_find(edit nodes: nodes.as_mut_slice(),rank: 1,response: 0,node: {node})"
        yield f"if r.tag!=0 or r.payload!=2 or nodes[1]!={node} or nodes[0]!=0: return false"
        yield "var v: FixedArray[u64,2]=fixed_new()"
        yield "v[1]=42"
        xywh=", ".join(f"{k}: f32_from_bits({b})" for k,b in zip(("x","y","width","height"),frame))
        yield f'let err=ses_history_layout(edit values: v.as_mut_slice(),rank: 1,dimension: b"{d}",frame: true,covered: {flag(covered)},{xywh},baseline: {flag(base is not None)},offset: f32_from_bits({base or 0}))'
        yield f'return err=={expected} and v[0]==0 and v[1]=={result.get("Ok",42)}'
    elif kind=="verdict":
        v,spent=xs
        yield f"if ses_test_delivery(is_verdict: false,verdict: {v}): return false"
        yield f"if ses_history_report({v})!={flag(spent and v!=0)}: return false"
        yield f"return ses_test_delivery(is_verdict: true,verdict: {v})=={flag(spent)}"
    elif kind=="answer":
        t,owner,auth,before,after,v,err,still=xs
        yield f"let step=ses_history_answer(authorized: {flag(auth)},verdict: {v},owner: {owner})"
        if not auth:
            assert before==after
            yield f"return step=={2 if owner==0 and v==8 else 0}"
        else:
            yield "if step!=1: return false"
            spent=v in (0,15,21)
            if spent:
                assert not still and after>before
            yield f"let action=ses_history_land(admitted: {flag(spent)},saved: {flag(spent)},next: {after},turns: {before})"
            yield f"return action=={2 if spent else int(after>before)} and ses_history_report({v})=={flag(err is not None)}"
    else:
        yield from more(kind,xs)


def replay():
    tests = []
    for i, line in enumerate(Path("oracle/vectors.jsonl").read_text().splitlines()):
        kind, *xs = json.loads(line)
        tests.append(f"pub fn test_ses_history_{kind}_{i}() -> bool:")
        tests.extend("\t"+s for s in case(kind, xs))
    return "\n".join(tests)+"\n"+Path("oracle/portable.lsrk").read_text()


def literal(s):
    return 'b"'+''.join('\\x%02x'%b for b in s.encode())+'"'


def more(kind,xs):
    if kind=="commit":
        v,tag,completed=xs
        yield f"let c=ses_history_commit(verdict: {v},delivery: true)"
        yield f"let d=ses_history_commit(verdict: {v},delivery: false)"
        yield f"return c.tag=={tag} and c.payload=={int(completed)} and d.tag=={tag} and d.payload==0"
    elif kind=="input":
        c,e,a,t,h=xs
        yield f"let r=ses_history_input(cause: {c},event: {e},action: {flag(a)},held: false)"
        yield f"return r.tag=={t} and r.payload=={h}"
    elif kind=="record":
        tag,n,c,length,entries,result=xs
        size=max(1,len(entries))
        yield f"var entries: FixedArray[SesBetween,{size}]=fixed_new()"
        for j,(at,op) in enumerate(entries):
            yield f"entries[{j}]=ses_between_new(turn: {at}, tag: {0 if op else 2},op: {op},arrival: 0, change: 0,source: 0)"
        yield f"var rows: FixedArray[SesHistoryRow,{max(1,len(result))}]=fixed_new()"
        view="entries.as_slice()"
        yield f"let count=ses_record(range: {tag},n: {n},cursor: {c},length: {length},count: {len(entries)},entries: {view},edit rows: rows.as_mut_slice())"
        for j,(rank,cursor,op) in enumerate(result):
            yield f"let r{j}=rows[{j}]"
            yield f"if r{j}.rank!={rank} or r{j}.cursor!={cursor} or r{j}.kind!={op}: return false"
        yield f"return count=={len(result)}"
    elif kind=="subject":
        s,tag,num,g,start,result=xs
        foreign="session " in result.get("Err","") and "ask `why`" in result.get("Err","")
        yield f'let q=ses_why(name: b"here",subject: {literal(s)})'
        yield f"if q.tag!={tag} or q.id!={num} or q.generation!={g} or q.start!={start} or q.foreign!={int(foreign)}: return false"
        visible=result.get("Ok")==1 and tag!=3
        path=result.get("Ok")==9
        route=2 if foreign else 7 if tag==1 else 8 if tag==3 else result.get("Ok",10)
        yield f"return ses_history_route(q:,shown: {flag(visible)},archive: 3,current: false,issued: false,path: {flag(path)})=={route}"
    elif kind=="writes":
        name,rows,result=xs
        yield f"var w: FixedArray[SesHistoryWrite,{len(rows)}]=fixed_new()"
        yield f"var p: FixedArray[u32,{len(rows)}]=fixed_new()"
        pool=""
        for i,(rank,pos,path,old) in enumerate(rows):
            yield f"w[{i}]=SesHistoryWrite(rank: {rank},index: {pos},first: {len(pool.encode())},count: {len(path.encode())},old: {int(old)})"
            pool+=path
        yield f"let r=ses_history_state(path: {literal(name)},declared: false,writes: w.as_slice(),text: {literal(pool)},edit picks: p.as_mut_slice())"
        if isinstance(result,dict):
            yield "return r.tag==3 and r.payload==0"
            return
        written,launched,earlier=result
        if launched:
            value,rank=map(int,launched.split(" at turn "))
            assert not earlier and not written
            yield f"return r.tag==2 and r.payload==1 and p[0]=={value} and w[p[0]].rank=={rank}"
            return
        rank,index=written
        yield f"if r.tag!=1 or r.payload!={len(earlier)+1} or p[0]!={index} or w[p[0]].rank!={rank}: return false"
        for i,prev in enumerate(earlier,1):
            yield f"if w[p[{i}]].rank!={prev}: return false"
        yield "return true"
    elif kind=="request":
        t,facts,result=xs
        yield f"var facts: FixedArray[SesHistoryFact,{len(facts)}]=fixed_new()"
        pool=""
        for j,(tag,rank,id_,text) in enumerate(facts):
            yield f"facts[{j}]=SesHistoryFact(tag: {tag},rank: {rank},id: {id_},first: {len(pool)},count: {len(text)})"
            pool+=text
        yield f"let d=ses_history_request(ticket: {t},facts: facts.as_slice(),bytes: {literal(pool)})"
        if isinstance(result,dict):
            yield "return d.issue==0 and d.reason==0 and d.settled==0"
            return
        issue,settled=result
        pos=next(j+1 for j,(tag,rank,ticket,_) in enumerate(facts) if tag==1 and ticket==t and rank==issue)
        deadline,reason,other=0,0,0
        if settled:
            rank,how,why=settled
            deadline=rank+1
            if why=="a refused turn": reason=1
            elif why.startswith("superseded by request "): reason,other=2,int(why.split()[-1])
            elif why.startswith("left the route "): reason=3
            elif why=="its owner went": reason=4
            elif why=="Consumed": reason=5
            else:
                assert how=="completed",settled
                reason=6
        yield f"return d.issue=={pos} and d.reason=={reason} and d.next=={other} and d.settled=={deadline}"
    else:
        raise ValueError(kind)
