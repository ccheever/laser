import json
from pathlib import Path


def replay():
    import runpy
    project=runpy.run_path("oracle/expanded.py")["project"]
    tests=[]
    for i,line in enumerate(Path("oracle/vectors.jsonl").read_text().splitlines()):
        op,*a=json.loads(line)
        if op=="time":
            now,kind,v,ms,expected=a
            body=f"ses_cli_clock_time(now: {now}, kind: {kind}, verdict: {v}, ms: {ms})=={expected}"
        else:
            for j,lines in enumerate(project(op,a)):
                code="\n\t".join(lines)
                tests.append(f"pub fn test_ses_cli_{op}_{i}_{j}() -> bool:\n\t{code}\n")
            continue
        tests.append(f"pub fn test_ses_cli_{op}_{i}() -> bool:\n\treturn {body}\n")
    tests.extend(transitions())
    tests.append(Path("oracle/refusals.lsrk").read_text())
    return "\n".join(tests)


def transitions():
    """Only suspension protocol checks. The public calls run in Cargo."""
    begin="ses_cli_begin(session: 77,epoch: 13,launch: "
    attach,launch=begin+"false)",begin+"true)"
    undo="ses_cli_undo(session: 77,epoch: 13)"
    host="ses_cli_open_host(session: 77,epoch: 13)"
    cases=[
        (attach,[1,3,7],[],0),(attach,[1],[1],1),(attach,[1,3],[0,1],2),
        (launch,[2],[1],1),(launch,[2,4,7],[],0),(launch,[2,4,7],[0,0,1],1),
        (launch,[2,4,5],[0,1,1],1),(launch,[2,4,5,6,10],[0,1,0,1],3),
        (launch,[2,4,5,6,3,7],[0,1],0),(launch,[2,4,5,6,3],[0,1,0,0,1],2),
        (undo,[8,7],[],0),(undo,[8,9],[1],2),(undo,[8,9],[1,1],4),
        (host,[11,12,13,14,15,16,17],[],0),
        (host,[11,17],[2],5),(host,[11,12,13,14,17],[0,0,0,2],5),
        (host,[11,12,13,14,15,16,17],[0,0,0,0,2],6),
        (host,[11,12,13,14,15,16,17],[0,0,0,0,0,2],6),
        (host,[11,12,13,14,15,16,17],[0,0,0,0,2,1],1),
    ]
    for i in range(6):
        cases.append((host,list(range(11,12+i))+[17],[0]*i+[1],1))
    for j,(call,ops,status,err) in enumerate(cases):
        lines=[f"var q={call}"]
        for pos,op in enumerate(ops):
            st=status[pos] if pos<len(status) else 0
            lines.append(f"if q.op!={op} or q.serial!={pos+1} or q.session!=77 or q.epoch!=13 or q.resource!=1 or q.capacity!=0: return false")
            lines.append(f"q=ses_cli_next(q:,done: SesCompletion(session: 77,epoch: 13,serial: {pos+1},status: {st},resource: 1,payload: 0,count: 0))")
        lines.append(f"return q.op==0 and q.payload=={err} and q.serial=={len(ops)+1}")
        yield f"pub fn test_ses_cli_flow_{j}() -> bool:\n\t"+"\n\t".join(lines)+"\n"
    for j in range(10):
        s,e,n,st,r,c,op=77,13,1,0,1,0,2
        if j==0:s+=1
        if j==1:e+=1
        if j==2:n+=1
        if j==3:st=3
        if j==4:r+=1
        if j==5:c+=1
        if j==6:op=0
        if j==7:op=18
        if j==8:n=2**64-1
        if j==9:n=0
        serial=n if j==8 else 1
        yield f"""pub fn test_ses_cli_stale_{j}() -> bool:
	let q=SesRequest(session: 77,epoch: 13,serial: {serial},op: {op},resource: 1,payload: 0,capacity: 0)
	let got=ses_cli_next(q:,done: SesCompletion(session: {s},epoch: {e},serial: {n},status: {st},resource: {r},payload: 0,count: {c}))
	return got.op==q.op and got.serial==q.serial and got.payload==0
"""
