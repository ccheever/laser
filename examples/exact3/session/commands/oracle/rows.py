"""Replay the recorded Rust cases through the multi-row APIs."""
import json
from pathlib import Path
from expanded import flag, lit, write
from render import replay as scalar_tests

def row_tests():
    tests=[]
    def case(lines):
        body="\n\t".join(lines)
        tests.append(f"pub fn test_ses_cli_rows_{len(tests)}() -> bool:\n\t{body}\n")
    loss=[]
    for line in Path("oracle/vectors.jsonl").read_text().splitlines():
        op,*a=json.loads(line)
        if op=="time":
            now,kind,v,ms,result=a
            case(["var rows: FixedArray[SesCliTurn,1]=fixed_new()",
                  f"rows[0]=SesCliTurn(kind: {kind},verdict: {v},ms: {ms},ticket: 0)",
                  f"return ses_cli_fold(now: {now},rows: rows.as_slice())=={result}"])
        if op=="policy" and a[0]=="settle":
            (v,d,t,s,w),accepted=a[1:]
            case(["var rows: FixedArray[SesCliTurn,1]=fixed_new()",
                  f"rows[0]=SesCliTurn(kind: {3 if d else 0},verdict: {v},ms: 0.0,ticket: {t})",
                  f"return ses_cli_refusal(rows: rows.as_slice(),supplied: {flag(s)},wanted: {w})=={int(not accepted)}"])
        if op=="policy" and a[0]=="released":
            (host,ticket,keys),answer=a[1:]
            case([f"var keys: FixedArray[u64,{max(1,len(keys))}]=fixed_new()",
                  *[f"keys[{j}]={key}" for j,key in enumerate(keys)],
                  "var work: FixedArray[u64,1]=fixed_new()",f"work[0]={ticket}",
                  "var sel: FixedArray[u32,1]=fixed_new()",
                  f"return ses_cli_filter(host: {flag(host)},last: true,keys: keys.as_slice().take({len(keys)}),work: work.as_slice(),edit selected: sel.as_mut_slice())=={int(answer)}"])
        if op!="loss": continue
        i,u,r,c,w,p,s,msg,lost=a
        if msg: loss.append((msg,lost,i>=3))
        if i!=4: continue
        text="".join(m+l for m,l,_ in loss)
        size=len(text.encode())
        call=f'ses_cli_losses(has_reason: {flag(s is not None)},unsaved: {u},refused: {r},unconfirmed: {c},within: {w},replies: {p},reason: {lit(s or "")},edit rows: rows.as_mut_slice(),edit dst: buf.as_mut_slice()'
        lines=["var rows: FixedArray[SesCliFinding,5]=fixed_new()",f"var buf: FixedArray[u8,{max(1,size)}]=fixed_new()"]
        if size: lines.append(f"if {call}.take_mut({size-1}))!= -1: return false")
        lines.append(f"if {call})!={len(loss)}: return false")
        at=0
        for j,(m,l,warn) in enumerate(loss):
            mid=at+len(m.encode())
            end=mid+len(l.encode())
            lines.extend([f"let r{j}=rows[{j}]",f"if r{j}.start!={at} or r{j}.middle!={mid} or r{j}.end!={end} or r{j}.warning!={int(warn)}: return false"])
            at=end
        case(lines+[f"return buf.as_slice().eq_at(0,{lit(text)})"])
        loss=[]
    assert not loss
    case(write('ses_cli_rule(name: b"session.refused",edit dst: buf.as_mut_slice())',"Read the rule for session.refused"))
    for v in range(22):
        lines=[]
        for host,supplied in [(True,True),(True,False),(False,True)]:
            answer=0 if v==0 else 1 if v in (15,21) else 2 if not host and v==6 else 3 if supplied and v==8 else 4
            lines.append(f"if ses_cli_delivery(host: {flag(host)},supplied: {flag(supplied)},verdict: {v})!={answer}: return false")
        case(lines+["return true"])
    for tag,text in enumerate(["test: msg","the session failed: msg","the session did not start: msg","no node has test id `test`","test: the inspected source is unavailable; reopen the app","test: the inspected range is unavailable; reopen the app"]):
        case(write(f'ses_cli_detail(tag: {tag},name: b"test",detail: b"msg",edit dst: buf.as_mut_slice())',text))
    for action,suffix in [(2,": the session abandoned this release by restoring a checkpoint"),(3,": the request's owner lease has changed"),(4,"")]:
        case(write(f'ses_cli_answering(ticket: 77,action: {action},edit dst: buf.as_mut_slice())',"answering 77"+suffix))
    case(write('ses_cli_summary(total: 100,failed: 0,edit dst: buf.as_mut_slice())',"100 tests, 0 failed"))
    tests.append(Path("oracle/rows.lsrk").read_text())
    return "\n".join(tests)

def replay():
    return scalar_tests()+"\n"+row_tests()
