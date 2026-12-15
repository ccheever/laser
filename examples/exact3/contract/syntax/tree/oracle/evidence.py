import ast, csv
from collections import Counter
import os, re, platform, hashlib, json
from pathlib import Path
def read(path): return Path(path).read_text()
def count(path): return len(read(path).splitlines())
def sha(path): return hashlib.sha256(Path(path).read_bytes()).hexdigest()
ok,total,residual=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',read("native.log")).groups())
assert ok+residual==total and "LEAN CHECKED" in read("verify.log")
assert f"LEAN {ok}/{total}" in read("wasm.log") and "4 wasm state queries passed" in read("wasm.log")
passed,n=map(int,re.search(r'(\d+)/(\d+) passed',read("parity.log")).groups())
assert passed==n>0 and read("suite.result").strip()==f"{n} wasm parity tests passed"
checks=read("vectors.lsrk").count("if not (")
batches=[len(ast.literal_eval(line.split("cs_tree_test_ranges(",1)[1].rsplit("))",1)[0])) for line in read("vectors.lsrk").splitlines() if "cs_tree_test_ranges(" in line]
assert all(x>0 and x%16==0 for x in batches)
def categories(name): return dict(sorted(Counter(line.split()[0] for line in read(name).splitlines()).items()))
def passed_count(path):
    return sum(map(int,re.findall(r'test result: ok\. (\d+) passed; 0 failed;',read(path))))
syntax=passed_count("harvest.log")
dep_log=read("integrated.log").split("Running tests/allowlist_regressions.rs",1)[1]
dependent=int(re.search(r"test result: ok\. (\d+) passed; 0 failed;",dep_log)[1])
assert passed_count("integrated.log")==syntax+dependent
assert syntax>0 and dependent>0 and "allowlist_regressions" in read("integrated.log")
exports=set(read("exports").split())
def called(folder): return {p.name for p in Path(folder).iterdir()}
integrated,probed=called("integrated.calls"),called("probe.calls")
assert exports and integrated and exports==integrated|probed, sorted(exports-integrated-probed)
assert passed_count("probe.log")>0
group=Path(__file__).resolve().parents[1]
with (group/"coverage.csv").open() as ledger:
    rows=list(csv.DictReader(ledger))
assert len(rows)==len(set(row["rust_path"] for row in rows))
for row in rows:
    ref=Path(os.environ["RUST_TREE"])/row["rust_path"]
    assert int(row["rust_lines"])==ref.read_bytes().count(b"\n"),ref
    assert all((group.parent/k).is_file() for k in row["k_paths"].split())
    assert row["kind"]!="test" or row["status"]!="complete"
result={
    "reference_lines":{row["rust_path"]:int(row["rust_lines"]) for row in rows},
    "scope":"tree", "compiler_sha256":sha(os.environ["LASER"]), "host":platform.platform(), "compiler_pin":os.environ["K_PIN"],
    "exact3_pin":os.environ["EXACT3_PIN"], "rustc":read("rustc").strip(),
    "module_sha256":sha("joined.lsrk"),"tests_sha256":sha("checks.lsrk"),
    "rungs":{
        "3":{"commands":["python3 oracle/adapter/install.py","python3 oracle/adapter/trace.py","cargo test --offline --locked -p contract-syntax -p contract-validate","cargo test --offline --locked -p contract-syntax --lib ast::tree_probe"],
             "contract-syntax":syntax,"contract-validate":dependent,"supplemental_tests":passed_count("probe.log"),
             "exports":len(exports),"original_suite_calls":sorted(integrated),
             "supplemental_only_calls":sorted(probed-integrated)},
        "1":{"commands":["python3 ../oracle/join.py . lex tree","python3 oracle/schema.py","laser verify joined.lsrk --lean --target=native64","laser build joined.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libtree.a","laser build joined.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_state_of","node oracle/wasm.js"],
             "sites":total,"approved":ok,"residual":residual,"wasm_queries":4},
        "2":{"commands":["cargo test --offline --locked -p contract-syntax","cargo build --offline --locked --release -p contract-syntax --message-format=json-render-diagnostics","python3 oracle/link.py vectors","./vectors","cmp vectors.lsrk oracle/vectors.lsrk","laser test checks.lsrk","python3 oracle/wasm.py","python3 oracle/mutations.py"],
             "harvest_tests":passed_count("harvest.log"),"calls":count("inputs"),"unique":count("unique"),
             "calls_by_api":categories("inputs"),"unique_by_api":categories("unique"),
             "vectors":checks-len(batches)+sum(batches)//16,"assertions":checks,"wasm_tests":n,"parity_tests":n,"rejected":read("rejected").splitlines()}
    }
}
Path("evidence.json").write_text(json.dumps(result,indent=2)+"\n")
print("Evidence written to",Path("evidence.json").resolve())
