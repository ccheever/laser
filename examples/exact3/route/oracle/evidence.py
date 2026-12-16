"""Derive counts from this run and refuse stale or incomplete evidence."""
import collections
import csv
import gzip
import hashlib
import json
import os
import platform
import re
from pathlib import Path

S = Path(os.environ["S"])
pin = (S/"pilot-pin").read_text().strip()
rustc = (S/"rustc.log").read_text().strip()
channel = re.search(r'channel = "([^"]+)"', (Path(os.environ["R"])/"rust-toolchain.toml").read_text())[1]
assert rustc.split()[1] == channel
assert pin == (S/"route-pin").read_text().strip()
reference = re.search(r'Exact3 ' + chr(96) + r'([0-9a-f]{40})', Path("../PORTING.md").read_text())[1]


def log(name):
    return (S/(name+".log")).read_text()


def count(name, word):
    return int(re.search(r"(\d+) "+word, log(name))[1])


def check_tests(name):
    totals = collections.Counter()
    for line in log(name).splitlines():
        if "Running " in line:
            # Cargo has used both a flat deps folder and per-package output.
            dependent = ("/exact-core-route/" in line or "exact_core_route-" in line
                         or any("tests/"+t+".rs" in line for t in ("queries","url_tables","urls")))
            group = "exact-core-route" if dependent else "exact-route"
        if line.startswith("test result:"):
            n = re.match(r"test result: ok\. (\d+) passed; 0 failed; 0 ignored; 0 measured; 0 filtered out",line)
            assert n, line
            totals[group] += int(n[1])
    return dict(totals)


rows = list(csv.DictReader(Path("coverage.csv").open()))
assert len(rows)==8 and sum(int(r["rust_lines"]) for r in rows)==4556
for row in rows:
    path = Path(os.environ["R"])/row["rust_path"]
    assert len(path.read_bytes().split(b"\n"))==int(row["rust_lines"]),path
    for target in row["k_paths"].split():
        assert Path(target).exists(),target
cert = re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual",log("native"))
approved,lean_total,residual = map(int,cert.groups())
assert approved+residual==lean_total
assert f"{approved}/{lean_total} sites Lean-certified" in (S/"verify.txt").read_text()
assert f"LEAN {approved}/{lean_total}" in log("wasm")
assert f"{approved}/{lean_total} CheckIr sites approved by Lean" in log("forced")
vectors=(S/"vectors.jsonl").read_bytes()
assert gzip.decompress(Path("oracle/vectors.jsonl.gz").read_bytes())==vectors
n=len(vectors.splitlines())
assert n == count("harvest","Rust vectors") == count("compare","native differential")
assert n == count("wasm-run","Wasm32 responses") == count("asan","forced responses")
assert "refusal and retry passed" in log("compare")
batches=[list(map(int,line.split()[3:])) for line in log("sample").splitlines() if line.startswith("laser test vectors ")]
samples=[i for batch in batches for i in batch]
assert len(set(samples))==len(samples) and (set(range(5315,5325)) | set(range(5609,5623))) <= set(samples)
parity=re.findall(r"(\d+)/(\d+) passed", log("sample"))
private=sum(len(re.findall("^pub fn test_",src.read_text(),re.M)) for src in (S/"route.lsrk",Path("tests.lsrk")))
assert len(parity)==len(batches)
for batch,(passed,batch_total) in zip(batches,parity):
    assert int(passed)==int(batch_total)==len(batch)+private
assert "1/1 passed" in log("hinge")
ops=collections.Counter(json.loads(json.loads(v)[0])["op"] for v in vectors.splitlines())
assert {json.loads(json.loads(vectors.splitlines()[i])[0])["op"] for i in samples}==set(ops)
killed=count("mutations","mutations refused")
assert killed==log("mutations").count("mismatch vector")
for name in ("M5","direct-lookup","reader-127"):
    assert name+" mismatch vector " in log("mutations")
assert "S2 rejected by test_route_shared_prefix" in log("shared")
assert "S4 rejected by test_route_text_header" in log("shared")
assert "3/3 passed" in log("guards")
grammar=re.search(r"(\d+) grammar cases per entry, (\d+) envelope refusals, seed (\d+)",log("grammar"))
generated,refusals,seed=map(int,grammar.groups())
assert generated>=1000000 and 0<refusals<generated
manifest=Path("oracle/sweeps/manifest.json")
sweep=json.loads(manifest.read_text())
assert pin==sweep["compiler_pin"] and "hashes verified" in log("km-verified")
assert sum(r["initial_refusals"]+r["followup_refusals"]+r["equivalent"] for r in sweep["files"].values())==count("km-verified","seeded")
audit_seeds = {f"A{i}" for i in range(1,16) if i!=8} | {"A8a","A8b"}
assert audit_seeds==set(re.findall(r"^(A\d+[ab]?) mismatch vector",log("mutations"),re.M))
shared=(S/"shared/route.lsrk").read_bytes()
assert shared==(S/"route.lsrk").read_bytes()+Path("shared/route_table.lsrk").read_bytes()
sa,st=map(int,re.search(r"(\d+)/(\d+) sites Lean-certified",log("shared")).groups())
shared_mutations=count("shared","shared mutations refused")
assert shared_mutations==log("shared").count("rejected by test_route_") and shared_mutations>0
shared_counts={}
for module,fixture in [("shared_import","shared_import"),("builder","shared_builder")]:
    passed,total_cases=map(int,re.search(rf"3-arm parity test {module}\.lsrk: (\d+)/(\d+) passed",log("shared")).groups())
    new_cases=len(re.findall("^pub fn test_", Path(f"oracle/{fixture}.lsrk").read_text(),re.M))
    repeated=len(re.findall(b"^pub fn test_",shared,re.M)) if module=="builder" else 0
    assert passed==total_cases==new_cases+repeated and new_cases>0
    shared_counts[module]=new_cases
column_manifest=Path("oracle/column-sweeps/manifest.json")
column_sweep=json.loads(column_manifest.read_text())
assert pin==column_sweep["compiler_pin"] and "hashes verified" in log("columns-km")
assert sum(sum(r[k] for k in ("initial_refusals","followup_refusals","equivalent"))
           for r in column_sweep["files"].values())==count("columns-km","seeded")==80
column_ops={name:ops[name] for name in ("rects","project","layout")}
matched,short,bad=map(int,re.search(r"(\d+) Rust column vectors, (\d+) short destinations and (\d+) refusals passed",log("columns")).groups())
assert matched==sum(column_ops.values())==336 and short==314 and bad==11
column_tests={}
for module in ("columns_test","settled_test","column_guards"):
    stream="column-guards" if module=="column_guards" else "columns"
    passed,total_cases=map(int,re.search(rf"3-arm parity test {module}\.lsrk: (\d+)/(\d+) passed",log(stream)).groups())
    fixture=Path(f"oracle/{module}.lsrk").read_bytes()
    assert (S/f"columns/{module}.lsrk").read_bytes()==fixture
    assert passed==total_cases==len(re.findall(b"^pub fn test_",fixture,re.M))>0
    column_tests[module]=passed
column_modules={}
for module,source in [("columns",Path("shared/columns.lsrk").read_bytes()),
                      ("route",shared+Path("shared/settled.lsrk").read_bytes())]:
    assert (S/f"columns/{module}.lsrk").read_bytes()==source
    verify=(S/f"columns/{module}.verify").read_text()
    checked,total=map(int,re.search(r"(\d+)/(\d+) sites Lean-certified",verify).groups())
    assert "LEAN CHECKED" in verify and 0<checked<=total
    column_modules[module]={"sha256":hashlib.sha256(source).hexdigest(),"lean_approved":checked,
                            "lean_total":total,"lean_residual":total-checked}
original=check_tests("rust-release")
integrated=check_tests("integrate")
assert original=={"exact-route":40} and integrated=={"exact-route":40,"exact-core-route":22}
# Require one actual passing record for every planned part. A duplicate
# cannot compensate for a missing case, even if totals happen to agree.
parts=json.loads((S/"parts.json").read_text())
assert len(parts)==n and all(x==1 for i,x in enumerate(parts) if i not in (2108,2109))
assert parts[2108]==parts[2109]==512
sizes=json.loads((S/"words.json").read_text())
over={i:w for i,w in enumerate(sizes) if w>1048576}
assert set(over)=={2108,2109}
calls=sum(parts)
expected={(i,j) for i,k in enumerate(parts) for j in range(k)}
passed=log("pilot-results").splitlines()
assert passed.pop()==f"{calls} Pilot calls passed" and len(passed)==calls
for line in passed:
    tag,i,j=line.split()
    assert tag=="pass"
    expected.remove((int(i),int(j)))
assert not expected
extra=parts[2108]+parts[2109]+2
assert count("pack-fast","packed responses")==n+extra==count("pack-san","packed responses")
packed_cert = re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual",log("pnative"))
pa,pt,pr=map(int,packed_cert.groups())
assert pa+pr==pt and packed_cert[0] in log("pforced")
assert "test result: ok. 1 passed" in log("capacity")
boundary=re.search(r"chain checked at (\d+) and (\d+) rows, published and searched at (\d+)",log("capacity"))
before,after,published=map(int,boundary.groups())
assert before+1==after==published==218304
controls=count("controls","adapter answers matched and early returns refused, including AF1")
names=re.findall(r'^discarded K result refused (.+)$',log("controls"),re.M)
assert controls==len(names)==len(set(names)) and "canonical" in names
assert (S/"stock-probes.txt").read_bytes()==(S/"adapter-probes.txt").read_bytes()
assert set(names)=={line.split()[0] for line in (S/"stock-probes.txt").read_text().splitlines()}
coverage=collections.Counter(row["status"] for row in rows)
report={
    "crate":"exact-route", "exact3_pin":reference, "compiler_pin":pin,
    "rustc":rustc, "host":platform.platform(), "command":"bash check.sh",
    "coverage":{"complete_source_files":coverage["complete"],"partial_source_files":coverage["partial"],"replayed_rust_test_files":coverage["replayed"],
                "lines":sum(int(r["rust_lines"]) for r in rows),"cumulative_rung":min(int(r["rung"]) for r in rows)},
    "mobile_columns":{"commands":["bash oracle/columns.sh","bash oracle/column-guards.sh","python3 oracle/column-report.py"],
                      "modules":column_modules,"three_arm_tests":column_tests,"rust_vectors":column_ops,
                      "short_destinations":short,"refusals":bad,
                      "manifest_sha256":hashlib.sha256(column_manifest.read_bytes()).hexdigest(),
                      "verified_sweeps":column_sweep["files"]},
    "shared_table":{"command":"bash oracle/shared.sh --verified","three_arm_tests":shared_counts,
                    "mutations_refused":shared_mutations,
                    "module_sha256":hashlib.sha256(shared).hexdigest(),
                    "lean_approved":sa,"lean_total":st,"lean_residual":st-sa},
    "rungs":{
        "1":{"passed":True,"commands":["bash oracle/build.sh","bash oracle/hinge.sh"],
             "targets":["native64","wasm32"],"lean_approved":approved,
             "lean_total":lean_total,"lean_residual":residual,"hinge_cases":count("hinge","hinge cases")},
        "2":{"passed":True,"commands":[
            "cargo test --offline --locked --release -p exact-route -- --test-threads=3",
            "bash oracle/reference.sh","HARVEST_ONLY=1 python3 oracle/compare.py",
            "python3 oracle/compare.py","bash oracle/grammar.sh","bash oracle/guards.sh","node oracle/wasm.js","bash oracle/forced.sh",
            "python3 oracle/replay.py "+" ".join(map(str,samples)),
            "python3 oracle/pieces.py","bash oracle/packed.sh",
            "bash oracle/pilot.sh","python3 oracle/km-report.py"],
            "grammar":{"seed":seed,"cases_per_operation":generated,"envelope_refusals_per_entry":refusals,
                       "operations":"canonical component location fragment fragment_id segment search protocol check lookup match pattern chain".split(),
                       "json_entries":["route_run","route_again"],"source_sha256":hashlib.sha256(Path("oracle/grammar.rs").read_bytes()).hexdigest()},
            "named_mutations":{"mode":"verified recorded refusals","route":killed,"shared":shared_mutations,
                "record_commands":["python3 oracle/mutate.py","bash oracle/shared.sh"]},
            "verified_sweeps":{"manifest_sha256":hashlib.sha256(manifest.read_bytes()).hexdigest(),"files":sweep["files"]},
            "three_arm_guard_module":3,
            "rust_tests":original,"vector_seed":1038,"operations":ops,
            "vectors_sha256":hashlib.sha256(vectors).hexdigest(),"rust_vectors":n,
            "native_optimized":n,"forced_asan_ubsan":n,"wasm32":n,
            "laser_test_vectors":len(samples),"three_arm_k_tests":private,"laser_test_batches":len(batches),
            "mutations_refused":killed,"independent_seeds_refused":len(audit_seeds),"three_arm_vectors":len(samples),"three_arm_vector_ids":samples,
            "packed_pilot_calls":calls,"packed_pilot_full_input_vectors":n-4,
            "packed_pilot_split_vectors":2,"packed_pilot_shorter_vectors":2,
            "pilot_coverage":[
                f"All {n:,} original vectors ran at full size on optimized native, forced ASan/UBSan and Wasm32.",
                f"Only {len(samples)} vectors ran on all three arms of the original word implementation. The separate packed replay used byte slices. The same packed K ran on both native builds with all original inputs and every additional piece.",
                "For vectors 2108 and 2109 each 4,096-segment prefix was split into 512 groups of eight. Every group retained the root and both suffixes. The recombined visit count was 20,490.",
                "The 16,384-byte protocol round trip timed out in Pilot. For 167 and 5252 Pilot used one x, the smallest nonempty payload, with the original escaping, query and fragment. Both native builds ran the full 16,384 bytes.",
                "The three 200-screen vectors used 100 million Pilot fuel units to run the original inputs intact. Other calls used five million."
            ],
            "packed_native_optimized":n+extra,"packed_forced_asan_ubsan":n+extra,
            "packed_lean_approved":pa,"packed_lean_total":pt,"packed_lean_residual":pr,
            "packed_source_sha256":hashlib.sha256((S/"packed.lsrk").read_bytes()).hexdigest(),
            "oversize_words":over},
        "3":{"commands":["bash oracle/adapter/run.sh"],"integrated_tests":integrated,
             "capacity_probe":{"successful_checks":[before,after],"published_and_searched":published},
             "adapter_probes":{"entries":controls,"early_returns_refused":controls,"discarded_results_refused_by_source_review":len(names),
                               "transcript_sha256":hashlib.sha256((S/"stock-probes.txt").read_bytes()).hexdigest()},"integration_passed":True,"credited":True},
        "4":{"commands":[],"reviews":0,"credited":False}
    }
}
lean=report["rungs"]["1"]
assert lean["lean_total"] == lean["lean_approved"] + lean["lean_residual"]
(S/"evidence.json").write_text(json.dumps(report,indent=2)+"\n")
print("Wrote", S/"evidence.json", "Cumulative rung",report["coverage"]["cumulative_rung"])
