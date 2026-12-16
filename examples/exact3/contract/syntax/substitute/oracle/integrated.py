from pathlib import Path as P
import json,re,os
root=P(os.environ["RUST_TREE"])
for crate in ("syntax","validate"):
    for f in (root/"contract"/crate/"tests").rglob("*"):
        if f.is_file():assert f.read_bytes()==(P("work")/f.relative_to(root)).read_bytes()
log=P("integrated.log").read_text()
assert "allowlist_regressions.rs" in log
syntax,dep=log.split("Running unittests src/lib.rs",2)[1:]
def count(s):
    return sum(map(int,re.findall(r"test result: ok\. (\d+) passed",s)))
assert count(syntax)>0 and count(dep)>0
data=json.loads(P("evidence.json").read_text())
data["rungs"]["3"]=dict(syntax=count(syntax),validate=count(dep),commands=[
    "python3 -B oracle/adapter/install.py","cargo test --offline --locked -p contract-syntax -p contract-validate"])
P("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
print("Evidence",P.cwd()/"evidence.json")
