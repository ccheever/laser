import hashlib,json,os,re,subprocess,sys
from pathlib import Path
from vectors import cases,unpack,lzma
def assemble(order):
    return "".join(re.sub(r"(?m)^from .*\n","",Path(f).read_text()).replace("pub record ","record ")+"\n" for f in Path(order).read_text().split())
def replay(path,data,run):
    path.write_text(data)
    key=hashlib.sha256((os.environ["K_PIN"]+data).encode()).hexdigest()
    cache=path.with_name(key+".json")
    args=(os.environ["LASER"],"test",path,"--pilot-fuel","200000000","--native-timeout-ms","3600000","--json")
    if cache.exists():
        result=json.loads(cache.read_text())
    else:
        result=json.loads(run(*args))
    assert result["ok"] and result["passed"]==len(re.findall(r"^pub fn test_",data,re.M))>0
    assert [entry["status"] for entry in result["entries"]]==["complete"]
    tests=result["entries"][0]["tests"]
    assert [t["name"] for t in tests]==re.findall(r"^pub fn (test_\w+)\(",data,re.M) and all(t["status"]=="passed" for t in tests)
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    cache.write_text(json.dumps(result))
    return dict(cache_key=key,tests=result["passed"],arms=result["arms"],command="$LASER test "+path.name+" --pilot-fuel 200000000 --native-timeout-ms 3600000 --json")
def frames(work,run):
    rows=list(unpack(lzma.decompress(Path("oracle/records.xz").read_bytes())))
    return replay(work/"frames.lsrk",assemble("frame.order")+Path("oracle/replay.lsrk").read_text()+"".join(cases(rows)),run)
def reports(work,run):
    from vectors import literal
    rows=list(unpack(lzma.decompress(Path("oracle/records.xz").read_bytes())))
    data=assemble("order")+Path("oracle/reports.lsrk").read_text()
    for i,row in enumerate(rows):
        a,b,c=[literal(x+b"\n" if x and x!=b"!panic" else x) for x in row[7:]]
        data+=f'pub fn test_report_{i}() -> bool:\n\tlet s={literal(row[0])}\n\treturn gm_replay_reports(s:, a: {a}, b: {b}, c: {c})\n'
    return replay(work/"reports.lsrk",data,run)
