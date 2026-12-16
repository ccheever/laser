"""Render stock responses as direct K calls on all backends."""
from pathlib import Path
import json


def lit(s):
    return 'b"'+''.join(f'\\x{x:02x}' for x in s.encode())+'"'


def b(v):
    return str(v).lower()


def record(host,target):
    kind,key,prop,line,col,end=target
    return (f"ses_paint_record(edit row: row.as_mut_slice(),edit bytes: data.as_mut_slice(),host: {lit(host)},"
            f"kind: {kind},key: {lit(key)},property: {lit(prop)},line: {line},col: {col},end: {end})")


def replay():
    s=Path("oracle/replay.lsrk").read_text()+"\n"+Path("oracle/worker_tests.lsrk").read_text()
    for i,raw in enumerate(Path("oracle/vectors.jsonl").read_text().splitlines()):
        tag,*row=json.loads(raw)
        s+=f"\npub fn test_ses_jobs_{tag}_{i}() -> bool:\n"
        if tag=="walk":
            registered,app,depth,states,state,text=row
            flags=int(depth is not None)+2*int(states is not None)
            s+=f"\tlet call=ses_jobs_verify(verifier: {int(registered)},app: {int(app)},flags: {flags},depth: {depth or 0},states: {states or 0},merge: 1)\n"
            s+=f"\tif call.state!={state}: return false\n"
            s+=f"\tvar dst: FixedArray[u8,96]=fixed_new()\n"
            s+=f"\tfor j in 0..<{len(text)}:\n\t\tif ses_jobs_bounds(worker: call,edit dst: dst.as_mut_slice().take_mut(j))!= -1: return false\n"
            s+=f"\treturn ses_jobs_bounds(worker: call,edit dst: dst.as_mut_slice().take_mut({len(text)}))=={len(text)} and dst.as_slice().eq_at(0,{lit(text)})\n"
        elif tag=="valid":
            host,ok=row
            s+=f"\treturn ses_handle_valid(host: {lit(host)})=={b(ok)}\n"
        elif tag=="order":
            keys,order,busy,next_busy,unknown=row
            s+="\tvar rows: FixedArray[u64,32]=fixed_new()\n\tvar data: FixedArray[u8,80]=fixed_new()\n"
            for j,key in enumerate(keys):
                host=lit("ios" if j==2 else "web")
                s+=f"\tif ses_handle_start(edit rows: rows.as_mut_slice(),edit data: data.as_mut_slice(),key: {lit(key)},host: {host})!={j+1}: return false\n"
            for j,ticket in enumerate(order):
                s+=f"\tif ses_handle_info(rows: rows.as_slice(),ordinal: {j})!={ticket}: return false\n"
            s+=f"""	if ses_handle_blocked(rows: rows.as_slice(),data: data.as_slice(),host: b"web")!=2: return false
	if not ses_jobs_text(tag: 1,key: {lit(keys[1])},detail: b"web",want: {lit(busy)}): return false
	if ses_handle_finish(edit rows: rows.as_mut_slice(),data: data.as_slice(),key: {lit(keys[1])},accepted: true,at: 4)!=4294967298: return false
	if ses_handle_blocked(rows: rows.as_slice(),data: data.as_slice(),host: b"web")!=5: return false
	if not ses_jobs_text(tag: 1,key: {lit(keys[4])},detail: b"web",want: {lit(next_busy)}): return false
	return (ses_handle_blocked(rows: rows.as_slice(),data: data.as_slice(),host: b"unknown")!=0)=={b(unknown)}
"""
        elif tag=="wait":
            key,bound,delta,closed,admitted,action,message=row
            at=0 if delta is None else 10+bound*1000000+delta
            s+=f"\treturn ses_jobs_trace(key: {lit(key)},within: {bound},finish: {at},closed: {b(closed)},admitted: {b(admitted)},action: {action},message: {lit(message)})\n"
        elif tag=="permit":
            before,request,result=row
            s+=f"\treturn ses_paint_publish(before: {before},request: {request})=={result}\n"
        elif tag=="offer":
            host,token,valid,value,admitted=row
            result=(3 if token else 1) if admitted else 0
            s+=f"""	var row: FixedArray[u32,7]=fixed_new()
	return ses_paint_offer(row: row.as_slice(),bytes: b"",host: {lit(host)},token: {b(token)},guard: false,valid: {b(valid)},live: false,cached: false,value: {lit(value)})=={result}
"""
        elif tag=="queue":
            host,left,right,barrier,published,superseded,success=row
            s+=f"""	var row: FixedArray[u32,7]=fixed_new()
	var data: FixedArray[u8,64]=fixed_new()
	if {record('web',left)}!=1: return false
	var permit: u8=0
"""
            if published:
                s+="\tpermit=ses_paint_publish(before: permit,request: 2)\n"
            if barrier:
                s+="\tif not ses_paint_barrier(edit row: row.as_mut_slice()): return false\n"
            s+=f"""	let change={record(host,right)}
	if change==2:
		let next=ses_paint_publish(before: permit,request: 1)
		if next!=0: permit=next
	else:
		if change!=1: return false
	if (ses_paint_publish(before: permit,request: 0)==1)!={b(superseded)}: return false
	return (ses_paint_publish(before: permit,request: 2)==2)=={b(success)}
"""
        else:
            raise ValueError(tag)
    for file in ("records","manifest","schema"):
        s+=Path("oracle",file+"_tests.lsrk").read_text().replace("ses_jobs_role_bytes(","ses_jobs_roles(")
    return s+Path("oracle/payload_tests.lsrk").read_text()+"\n"+Path("oracle/ingress_tests.lsrk").read_text()+"\n"+Path("oracle/declaration_tests.lsrk").read_text()
