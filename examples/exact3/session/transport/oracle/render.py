import json
import re
from pathlib import Path


def lit(raw):
    return 'b"'+''.join('\\x%02x'%c for c in raw)+'"'


def replay():
    lines=Path("oracle/paths.txt").read_text().splitlines()
    ident,default=lines[0].split()
    output=[]
    def case(i,call,expected):
        n=len(expected)
        output.append(f"""pub fn test_ses_transport_path_{i}() -> bool:
	var buf: FixedArray[u8, 256]=fixed_new()
	if {call}, edit dst: buf.as_mut_slice().take_mut({n-1}))!=-1: return false
	if {call}, edit dst: buf.as_mut_slice().take_mut({n}))!={n}: return false
	return buf.as_slice().eq_at(0,b"{expected}")
""")
    case("id",'ses_id(path: b"/"',ident)
    case("default",'ses_default_dir(app: b"/", resolved: b"/"',default)
    for i,line in enumerate(lines[1:]):
        raw,name=line.split(" ")
        temp=["","/","tmp","tmp/"][i%4]
        case(i,f'ses_socket(hash: ses_socket_feed(first: true,prior: 0,page: {lit(bytes.fromhex(raw))}), temp: b"{temp}"',
             temp+('/' if temp=='tmp' else '')+name)
    return '\n'.join(output)+Path('oracle/state.lsrk').read_text()+lines_replay()


def lines_replay():
    tests=[]
    messages=set()
    old=""
    for i,raw in enumerate(Path("oracle/lines.jsonl").read_text().splitlines(),1):
        row=json.loads(raw)
        action=0
        if "eof" in row:
            op,answer,actual,named,status=99,256,0,"",2
            messages.add((0,0,0,row["eof"].split(": ",1)[1],row["eof"]))
        else:
            assert row["sent"]["seq"]==i
            op,answer,actual,named=(row[k] for k in ("op","answer","seq","named"))
            code=row["code"]
            status={None:0,1:3,2:0,5:1}[code]
            if code==1: messages.add((1,actual,i,"",row["detail"]))
            if code==2: messages.add((2,0,0,row["detail"].split(": ",1)[1],row["detail"]))
            if code is not None and op!=99:
                result=row["result"]
                if result.startswith("Err(Refusal"):
                    action=5
                    detail,fix=re.findall('"([^"]+)"',result)
                    messages.add((3,0,0,"",detail))
                    messages.add((4,0,0,"",fix))
                elif result.startswith('Err("'):
                    action=4
                else:
                    action={"Idle":2,"Ended":1,"Err(Ended)":1,"[]":3,'""':3}[result]
        saved=row["saved"]
        tests.append(f"""pub fn test_ses_transport_line_{i}() -> bool:
	return ses_transport_line(op: {op},answer: {answer},sent: {i},actual: {actual},old: {lit(old.encode())},named: {lit(named.encode())},expected: {lit(saved.encode())},status: {status},action: {action})
""")
        old=saved
    for i,(kind,actual,sent,detail,expected) in enumerate(sorted(messages)):
        tests.append(f"""pub fn test_ses_transport_error_{i}() -> bool:
	return ses_transport_diagnostic(kind: {kind},actual: {actual},sent: {sent},detail: {lit(detail.encode())},expected: {lit(expected.encode())})
""")
    return "\n".join(tests)
