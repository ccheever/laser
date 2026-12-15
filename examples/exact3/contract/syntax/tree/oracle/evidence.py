import os, re, platform, hashlib, json
from pathlib import Path
group=Path(__file__).resolve().parents[1]
def pin(name,key):
    path=Path(os.environ.get("KPORT","."))/name
    return path.read_text().strip() if path.exists() else os.environ[key]
def read(path): return Path(path).read_text()
def count(path): return len(read(path).splitlines())
def sha(path): return hashlib.sha256(Path(path).read_bytes()).hexdigest()
ok,total,residual=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',read("native.log")).groups())
assert ok+residual==total and "LEAN CHECKED" in read("verify.log")
assert f"LEAN {ok}/{total}" in read("wasm.log") and "4 wasm state queries passed" in read("wasm.log")
passed,n=map(int,re.search(r'(\d+)/(\d+) passed',read("parity.log")).groups())
assert passed==n>0
def passed_count(path):
    return sum(map(int,re.findall(r'test result: ok\. (\d+) passed; 0 failed;',read(path))))
syntax=passed_count("harvest.log")
dependent=passed_count("integrated.log")-syntax
assert syntax>0 and dependent>0 and "allowlist_regressions" in read("integrated.log")
result={
    "scope":"tree", "compiler_sha256":sha(os.environ["LASER"]), "host":platform.platform(), "compiler_pin":pin("compiler-pin","K_PIN"),
    "exact3_pin":pin("exact3-pin","EXACT3_PIN"), "rustc":read("rustc").strip(),
    "module_sha256":sha("joined.lsrk"),"tests_sha256":sha("checks.lsrk"),
    "rungs":{
        "3":{"commands":["python3 oracle/adapter/install.py","cargo test --offline --locked -p contract-syntax -p contract-validate"],
             "contract-syntax":syntax,"contract-validate":dependent},
        "1":{"commands":["laser verify joined.lsrk --lean --target=native64","laser build joined.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libtree.a","laser build joined.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_state_of","node oracle/wasm.js"],
             "sites":total,"approved":ok,"residual":residual,"wasm_queries":4},
        "2":{"commands":["cargo test --offline --locked -p contract-syntax","cargo build --offline --locked --release -p contract-syntax","./vectors","cmp vectors.lsrk oracle/vectors.lsrk","laser test checks.lsrk","python3 oracle/mutations.py"],
             "harvest_tests":passed_count("harvest.log"),"calls":count("inputs"),"unique":count("unique"),
             "vectors":read("vectors.lsrk").count("if not ("),"parity_tests":n,"rejected":read("rejected").splitlines()}
    }
}
(group/"evidence.json").write_text(json.dumps(result,indent=2)+"\n")
