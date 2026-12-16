from pathlib import Path
import os, json, subprocess, re
from install import install
import provider
from suites import suites
work=Path(os.environ["TMPDIR"])
tree=work/"exact3"
provider.build(work)
install(work,tree,Path(os.environ["RUST_TREE"]))
trace=work/"trace.txt"
trace.unlink(missing_ok=True)
os.environ.update(DIST_LIB=str(work),DIST_BINDINGS=str(work/"traced.rs"),DIST_TRACE=str(trace))
args=["cargo","test","--locked","--offline","-p","exact-apple-tool","--lib","--","build::auth::","build::delivery::","--test-threads=1"]
with (work/"focused.log").open("w") as f:
    p=subprocess.run(args,cwd=tree,stdout=f,stderr=subprocess.STDOUT)
print((work/"focused.log").read_text()[-1500:],flush=True)
p.check_returncode()
counts=re.search(r"test result: ok[.] (\d+) passed; (\d+) failed; (\d+) ignored", (work/"focused.log").read_text())
assert counts and counts.groups()==("7","0","0")
hits=sorted(set(trace.read_text().splitlines()))
assert {"at_distribution_manifest","at_auth_selection","at_auth_hooks","at_auth_arguments","at_delivery_prepare","at_delivery_write_bundle","at_delivery_record","at_delivery_arguments","at_distribution_validate","at_distribution_canonical"}<=set(hits)
(work/"focused.json").write_text(json.dumps(dict(command=" ".join(args),entries=hits,passed=int(counts[1]),failed=int(counts[2]),loader=json.loads((work/"provider.json").read_text()))))
result=suites(tree,work,"linked")
(work/"linked.json").write_text(json.dumps(result))
