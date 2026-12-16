"""Run only the two new boundary vectors on the surviving mutations."""
from pathlib import Path
import json,os,shutil,subprocess,hashlib

def verify(sweep,body,work):
    rows=[r for r in sweep["rows"] if r["result"]=="SURVIVED"]
    directory=work/"guard-owner"
    directory.mkdir(exist_ok=True)
    script=Path("oracle/owner_guard.rs")
    case=Path("oracle/owner_guards.json")
    key=hashlib.sha256(json.dumps(sweep,sort_keys=True).encode()+body.encode()+script.read_bytes()+Path(__file__).read_bytes()).hexdigest()
    if case.exists():
        cache=json.loads(case.read_text())
        if cache["sha256"]==key: return cache
    e=os.environ.copy()
    if "AT_SDKROOT" in e: e["SDKROOT"]=e["AT_SDKROOT"]
    shutil.copyfile("../types.lsrk",directory/"types.lsrk")
    shutil.copyfile(script,directory/"guard.rs")
    def guard(code,tests,refuse):
        (directory/"core.lsrk").write_text(code)
        for cmd in [[e["LASER"],"build","core.lsrk","--release","--static-lib","libtestcore.a","--emit-abi","abi"],
                    ["rustc","-Awarnings","--edition=2021","guard.rs","-L.","-lstatic=testcore"]]:
            subprocess.run(cmd,cwd=directory,env=e,check=True,stdout=subprocess.DEVNULL)
        for test in tests:
            p=subprocess.run(["./guard",test],cwd=directory,env=e,capture_output=True,text=True)
            assert (p.returncode!=0)==refuse,(test,p.stderr)
            if refuse: assert "panicked" in p.stderr,p.stderr
    guards={"cell.len==0":"empty","extra!=as_i64(root.len)":"root"}
    guard(body,guards.values(),False)
    result=dict(sha256=key,refused=[],equivalent=[])
    for row in rows:
        before=Path(row["file"]).read_text().splitlines()[int(row["line"])-1]
        if row["was"]=="<" and row["became"]=="<=" and "if n<0: return n-extra" in before:
            assert body.index("if n==0: return 0",body.index("pub fn at_core_next"))<body.index(before)
            result["equivalent"].append(dict(line=row["line"],reason="n == 0 has already returned and n is immutable"))
            continue
        test=guards[row["was"]]
        after=before.replace(row["was"],row["became"],1)
        assert before!=after and body.count(before)==1
        guard(body.replace(before,after),[test],True)
        result["refused"].append(dict(line=row["line"],test=test))
    case.write_text(json.dumps(result,indent=2)+"\n")
    return result
