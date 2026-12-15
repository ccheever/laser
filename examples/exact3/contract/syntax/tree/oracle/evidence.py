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
import sys
sys.path.insert(0,str(Path(__file__).resolve().parent/"adapter"))
from skip import calls, require_calls
original,additional,probed=calls("integrated.calls"),calls("dependent.calls"),calls("probe.calls")
integrated=original|additional
assert original and additional and passed_count("dependent.log") and passed_count("driver.log")
require_calls(exports,integrated|probed)
require_calls(exports,probed)
faults=dict(line.split() for line in read("skips").splitlines())
require_calls(exports,set(faults))
assert passed_count("probe.log")>=passed_count("stock.log")>0
generated={k:int(n) for k,n in (line.split() for line in read("fuzz.log").splitlines())}
growth={k:generated.pop(k) for k in list(generated) if k.startswith("growth_")}
seed=generated.pop("seed")
invalid=generated.pop("invalid_utf8")
required={"cs_"+name for name in """part_attr state_attr state_of one_spelling_edit suggestion suggestion_step
is_scroll_document is_input_switch is_input_multiple edits_text input_control payload_control unsupported_input_type
text_input_type outcome_variant_from_name refinement_target_describe component_missing_props_message
file_unknown_component_message component_persists file_prop_default file_route_static_pages
tree_load tree_merge_map v_next_syntax_extend tree_order_sources name_spans_extend name_spans_name""".split()}
assert required==set(generated) and required<=exports and min(generated.values())>=1_000_000 and invalid>0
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
        "3":{"commands":["python3 oracle/adapter/install.py","python3 oracle/adapter/trace.py","cargo test --offline --locked -p contract-syntax -p contract-validate","cargo test --offline --locked -p contract-analyze -p contract-types -p contract-lower","cargo test --offline --locked -p contract --no-default-features --test control_names --test declarative_routing_1209 --test llp1249_record_updates --test multi_window_1212 --test plan_bytes --test tree_it","cargo test --offline --locked -p contract --no-default-features --no-fail-fast --test pages --test tree_miswiring --test tree_contextual (stock and adapter)","python3 oracle/adapter/compare.py","cargo test --offline --locked -p contract-syntax --lib ast::tree_probe","python3 oracle/adapter/skip.py"],
             "contract-syntax":syntax,"contract-validate":dependent,"supplemental_tests":passed_count("probe.log"),
             "analyze_types_lower":passed_count("dependent.log"),"driver":passed_count("driver.log"),
             "separate_driver_comparison":json.loads(read("comparison.json")),
             "stock_behavior_probes":passed_count("stock.log"),"early_returns_rejected":dict(Counter(faults.values())),
             "exports":len(exports),"syntax_validate_calls":sorted(original),"additional_suite_calls":sorted(additional),
             "original_suite_calls":sorted(integrated),
             "supplemental_only_calls":sorted(probed-integrated)},
        "1":{"commands":["python3 ../oracle/join.py . lex tree","python3 oracle/schema.py","laser verify joined.lsrk --lean --target=native64","laser build joined.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libtree.a","laser build joined.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_state_of","node oracle/wasm.js"],
             "sites":total,"approved":ok,"residual":residual,"wasm_queries":4},
        "2":{"commands":["cargo test --offline --locked -p contract-syntax","cargo build --offline --locked --release -p contract-syntax --message-format=json-render-diagnostics","python3 oracle/link.py fuzz","./fuzz","python3 oracle/link.py vectors","./vectors","cmp vectors.lsrk oracle/vectors.lsrk","laser test checks.lsrk","python3 oracle/wasm.py","python3 oracle/mutations.py"],
             "harvest_tests":passed_count("harvest.log"),"calls":count("inputs"),"unique":count("unique"),
             "conflict_timings":growth,"generated_per_entry":generated,"seed":seed,"invalid_utf8":invalid,
             "calls_by_api":categories("inputs"),"unique_by_api":categories("unique"),
             "vectors":checks-len(batches)+sum(batches)//16,"assertions":checks,"wasm_tests":n,"parity_tests":n,"rejected":read("rejected").splitlines()}
    }
}
Path("evidence.json").write_text(json.dumps(result,indent=2)+"\n")
print("Evidence written to",Path("evidence.json").resolve())
