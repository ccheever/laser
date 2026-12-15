"""Observe the unmodified test files with the original client over the original API."""
from collections import Counter
import json
import os
from pathlib import Path
import re
import shutil
import tempfile


def capture(run,work,dest):
    example=work/"session/tests/transport_capture"
    example.mkdir(exist_ok=True)
    lib=(work/"session/src/lib.rs").read_text()
    (example/"pick.rs").write_text(lib[lib.index("macro_rules! pick"):lib.index("mod abandoned;")])
    src=Path("oracle/adapter/client.rs").read_text()
    (example/"tags.rs").write_text(src[src.index("fn op_tag("):])
    shutil.copyfile("oracle/harvest.rs",example/"main.rs")
    with tempfile.TemporaryDirectory(dir=dest) as tmp:
        os.environ["SES_CAPTURE"]=tmp
        try:
            p=run("cargo","test","--offline","--locked","-p","exact-session","--test",
                  "transport_capture","--","--test-threads=1",cwd=work)
        finally:
            os.environ.pop("SES_CAPTURE")
            shutil.rmtree(example)
        data=[]
        inputs=Counter()
        for f in Path(tmp).glob("*.jsonl"):
            pending=None
            for line in f.read_text().splitlines():
                case,event=json.loads(line)
                if event[0]=="send":
                    assert pending is None
                    _,fd,seq,op,error=event
                    inputs[case or "worker"]+=1
                    if error:
                        data.append([case,seq,op,"send_error"])
                    else:
                        pending=event
                else:
                    assert pending
                    data.append([case,seq,op,*event])
                    pending=None
            assert pending is None
        cases=re.findall(r"^test (\S+) \.\.\. ok$",p.stdout,re.M)
        assert cases and data
        (dest/"harvest.json").write_text(json.dumps(data))
        print("Harvest",len(cases),"stock tests",len(data),"calls",flush=True)
        return dict(cases=cases,inputs=dict(sorted(inputs.items())),calls=len(data))


def replay_capture(run,dest,laser):
    from render import lit
    rows=json.loads((dest/"harvest.json").read_text())
    source=(dest/"suite.lsrk").read_text()
    funcs=[]
    for i,(_,sent,op,kind,*info) in enumerate(rows):
        if kind=="send_error":
            body=f"return ses_transport_failed_send(op: {op},sent: {sent})"
        else:
            actual,text,answer,err=info if info else (0,"",None,None)
            status=2 if kind=="closed" else 1 if err is not None else 0 if sent==actual else 3
            if answer is None:
                answer=255 if err is not None else 256
            expected=text if status<2 else ""
            body=f"return ses_transport_line(op: {op},answer: {answer},sent: {sent},actual: {actual},old: b\"\",named: {lit(text.encode())},expected: {lit(expected.encode())},status: {status},action: 99)"
        funcs.append(f"pub fn test_ses_transport_capture_{i}() -> bool:\n\t{body}\n")
    path=dest/"capture.lsrk"
    path.write_text(source+"\n"+"\n".join(funcs))
    outcome=json.loads(run(laser,"test",path,"--json","--pilot-fuel","200000000").stdout)
    assert outcome["ok"] and outcome["passed"]==path.read_text().count("pub fn test_")
    assert [entry["status"] for entry in outcome["entries"]]==["complete"]
    assert set(outcome["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    wasm=dest/"capture.wasm"
    run(laser,"build",path,"--release","--lean","--target=wasm32","-o",wasm)
    n=int(run("node","oracle/wasm.js",wasm).stdout)
    assert n==outcome["passed"]
    print("Capture replay",n,flush=True)
    return dict(passed=n,wasm=n,arms=outcome["arms"])
