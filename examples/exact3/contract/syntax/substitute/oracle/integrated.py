"""Verify that every original test ran with the same boundary observations."""
from pathlib import Path as P
from collections import Counter
import hashlib,json,re,os,subprocess
root=P(os.environ["RUST_TREE"])
for crate in ("syntax","validate"):
    for f in (root/"contract"/crate/"tests").rglob("*"):
        if f.is_file():
            assert f.read_bytes()==(P("work")/f.relative_to(root)).read_bytes()
src=P("contract/syntax/src")
assert (root/src/"inline/tests.rs").read_bytes()==(P("work")/src/"inline/tests.rs").read_bytes()
share=(root/src/"share.rs").read_bytes()
assert (P("work")/src/"share.rs").read_bytes().endswith(share[share.index(b"#[cfg(test)]"):])
log=P("integrated.log").read_text()
assert "allowlist_regressions.rs" in log
syntax,dep=log.split("Running unittests src/lib.rs",2)[1:]
def tests(s):
    cases=Counter(re.findall(r"^test (.+?) \.\.\. ok$",s,re.M))
    assert sum(map(int,re.findall(r"test result: ok\. (\d+) passed",s)))==sum(cases.values())>0
    return cases
assert tests(P("stock.log").read_text())==tests(log)
keys=Counter()
digest=hashlib.sha256()
with open("stock.trace","rb") as a,open("integrated.trace","rb") as b:
    for line in a:
        assert b.readline()==line
        digest.update(line)
        keys[line.split(b"\t",2)[1].decode()]+=1
    assert b.read()==b""
assert keys["share_calls"] and keys["share_props"] and keys["substituted"] and keys["resolved_derives"] and keys["expand_file"]
binary=re.search(r"Running unittests src/lib.rs \(([^\n]+)\)",log)[1]
skip={}
for op,case in [(1,"a_renamed_expression_let"),(2,"a_statement_let"),(3,"paginated_child_binders"),
                (6,"a_call_made_on_every_path"),(7,"a_repeated_computed_prop"),(8,"a_shared_derive"),
                (10,"calls_without_locals"),(13,"calls_without_locals")]:
    name,=[k for k in tests(syntax) if k.split("::")[-1].startswith(case)]
    bad=subprocess.run([binary,"--exact",name],cwd="work/contract/syntax",
        env=dict(os.environ,SU_SKIP=str(op),SU_TRACE=str(P("skip.trace").resolve())),
        stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    P(f"skip-{op}.log").write_text(bad.stdout)
    assert bad.returncode!=0 and "1 failed" in bad.stdout,(op,bad.stdout[-600:])
    skip[op]=name
data=json.loads(P("evidence.json").read_text())
data["rungs"]["3"]=dict(syntax=sum(tests(syntax).values()),validate=sum(tests(dep).values()),
    private=json.loads(P("private.json").read_text()),trace=keys,trace_sha256=digest.hexdigest(),skips_refused=skip,commands=[
    "python3 oracle/private.py","python3 -B oracle/adapter/install.py","python3 -B oracle/trace.py stock or integrated",
    "cargo test --offline --locked -p contract-syntax -p contract-validate",
    "cmp stock.trace integrated.trace","SU_SKIP=<op> <test binary> --exact <test>"])
P("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
print("Evidence",P.cwd()/"evidence.json")
