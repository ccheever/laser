from pathlib import Path
import hashlib, json, os, subprocess, csv

def extra(case):
    body=Path("oracle/protocol.lsrk").read_text()+"\n"
    for i,row in enumerate(json.loads(Path("oracle/regression.json").read_text())):
        body+=f"pub fn test_regression_{i}() -> bool:\n\t"+case(row).replace("\n","\n\t")+"\n"
    return body

def guard(lit):
    code=Path("oracle/guard.lsrk").read_text()
    s=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build.rs").read_text()
    for i,phrase in enumerate(["","if origin.is_some() || has_canvas {","products do not link Tier-2 text archives yet"]):
        text=s.replace(phrase,"") if phrase else s
        code+=f"pub fn test_guard_{i}() -> bool:\n\treturn at_core_source_guard({lit(text)})=={str(i==0).lower()}\n"
    return code

def verify(sweep,body,suite,work):
    with open("mutation-survivors.tsv") as fp:
        same={(r["file"],r["line"],r["was"],r["became"]) for r in csv.DictReader(fp,delimiter="\t") if r["reason"]}
    initial=0
    reruns=[]
    def test(source):
        (work/"challenge.lsrk").write_text(source+suite)
        e=os.environ.copy()
        if "AT_SDKROOT" in e: e["SDKROOT"]=e["AT_SDKROOT"]
        r=subprocess.run([e["LASER"],"test","challenge.lsrk","--json"],cwd=work,env=e,capture_output=True,text=True)
        data=json.loads(r.stdout)
        assert len(data["entries"])==1 and data["entries"][0]["status"]=="complete" and not data["entry_errors"]
        if not data["failed"]: assert r.returncode==0 and data["ok"]
        else: assert r.returncode==1 and not data["ok"]
        return [x["name"] for x in data["entries"][0]["tests"] if x["status"]=="failed"]
    assert not test(body)
    for file,rows in sweep["rows"].items():
        for r in rows:
            if r["result"]=="refused":
                initial+=1
                continue
            assert r["result"]=="SURVIVED"
            k=(file,r["line"],r["was"],r["became"])
            if k in same:
                same.remove(k)
                continue
            old=Path(file).read_text().splitlines()[int(r["line"])-1]
            new=old.replace(r["was"],r["became"],1)
            assert body.count("\n"+old+"\n")==1 and new!=old,k
            failed=test(body.replace("\n"+old+"\n","\n"+new+"\n"))
            if not failed: raise ValueError(k)
            reruns.append(dict(file=file,line=int(r["line"]),failed=failed))
    assert not same
    return dict(initial_refused=initial,additional_refused=reruns,command="laser test challenge.lsrk --json",
        equivalences=Path("mutation-survivors.tsv").read_text().splitlines()[1:],
        suite_sha256=hashlib.sha256(suite.encode()).hexdigest())
