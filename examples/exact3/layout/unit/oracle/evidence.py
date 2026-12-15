"""Only publish evidence after verifying each check's result and scope."""
from pathlib import Path
import hashlib
import json
import os
import platform
import re
import subprocess

root=Path(os.environ["KPORT"])
d=Path(os.environ["LANE_ROOT"])/"scratch/u"
def read(name):
    return (d/name).read_text()
def load(name):
    return json.loads(read(name))
def cargo(name):
    results=re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored",read(name))
    assert results
    totals=[sum(map(int,col)) for col in zip(*results)]
    assert totals[0]>0 and not totals[1]
    return dict(zip(("passed","failed","ignored"),totals))
def suite(name):
    run=load(name+".json")
    assert run["ok"] and run["failed"]==0 and run["arms"]==["native-o3","native-asan-ubsan","pilot"]
    return {key:run[key] for key in ("passed","failed","arms")}
def lean(module):
    v=load(module+"-verify.json")
    assert v["ok"] and v["verification_mode"]=="lean4" and v["lean_certify_ok"]
    total=v["lean_total_sites"]
    approved=v["lean_approved_sites"]
    return dict(approved=approved,total=total,residual=total-approved)
def command(*args):
    return subprocess.check_output(args,text=True).splitlines()[0]
assert (root/"compiler-pin").read_text().strip()==os.environ["LU_COMPILER_PIN"], "compiler changed during check.sh"
pin=(root/"exact3-pin").read_text().strip()
assert pin=="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"
checks={key:suite(key) for key in ["tests","replayed","audit_tests"]}
mutants=load("mutations.json")
assert len(mutants)>0 and all(mutants.values())
wasm=read("wasm.log")
assert "oversize refusal preserved destination" in wasm
packages={name:cargo(name+".log") for name in ["exact-layout-unit","exact-layout-shapes","exact-layout"]}
assert packages["exact-layout-unit"]==cargo("reference.log")
log=read("workspace-k.log").splitlines()
errors=[line for line in log if not line.startswith(("SITE ","CLASS "))]
assert len(errors)==5 and "Identical site, class and refusal lines" in read("live.log")
report={
    "crate":"exact-layout-unit","exact3_pin":pin,"compiler_pin":(root/"compiler-pin").read_text().strip(),
    "host":{"os":platform.system(),"release":platform.release(),"arch":platform.machine(),
            "rustc":command("rustc","--version"),"clang":command("clang","--version"),
            "node":command("node","--version")},
    "command":"bash check.sh",
    "rungs":{
        "1":{"commands":["laser build --release --lean --target=native64 (oracle/check.sh, oracle/build_audit.sh)",
            "laser verify $module.lsrk --lean --target=native64 (lib, check, audit)",
            "laser verify wasm.lsrk --lean --target=wasm32"],
            "sites":{name:lean(name) for name in ("lib","check","audit","wasm")}},
        "2":{"commands":["cargo test --offline --locked --release -p exact-layout-unit (default and --cfg exact_core_no_std)",
              "bash oracle/harvest.sh","bash oracle/check.sh","python3 oracle/audit_vectors.py",
              "laser test audit_tests.lsrk --target=native64 --json","python3 oracle/audit.py","python3 oracle/mutations.py"],
             "stock":cargo("reference.log"),"stock_exact_core_no_std":cargo("no_std.log"),"rust_vectors":load("vectors.json"),
             "sha256":{f:hashlib.sha256((d/f).read_bytes()).hexdigest() for f in ["arithmetic.bin","seed.txt","audit.bin"]},
             "laser_test":checks,"native_differential":read("compare.log").splitlines(),
             "mutants_refused":len(mutants),"mutations":list(mutants),
             "scope":"Arithmetic and example vectors. The 43 audit vectors include the ignored verdicts. Raw workspace dumps run natively."},
        "3":{"commands":["bash oracle/adapter/run.sh","cargo test --offline --locked --release -p $package"],
             "adapter":"oracle/adapter","packages":packages,"passed":sum(r["passed"] for r in packages.values()),
             "scope":"Default unmodified tests. The source scanner still inspects the pinned Rust files."}},
    "wasm":{"command":"bash oracle/wasm.sh","tests":int(re.search(r"(\d+) Wasm tests passed",wasm)[1]),
            "refusal":True,"row_limit":4096,"bytes":(d/"unit.wasm").stat().st_size},
    "ignored_audit":{"commands":["bash oracle/workspace.sh","bash oracle/dumps.sh","python3 oracle/audit.py"],
        "stock_exit":int(read("hourly.status")),"stock":"2 passed, 1 failed",
        "name":"floats_enter_only_where_the_table_says","passed":False,"parity":True,
        "site_lines":sum(l.startswith("SITE ") for l in log),"class_lines":sum(l.startswith("CLASS ") for l in log),
        "refusals":errors,"matched_lines":len(log)}
}
Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
print("Wrote evidence.json",report["rungs"]["3"]["passed"],"integrated passes")
