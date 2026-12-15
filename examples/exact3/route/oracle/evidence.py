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
pin = (Path(os.environ["KPORT"])/"compiler-pin").read_text().strip()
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
            group = "exact-core-route" if "/exact-core-route/" in line else "exact-route"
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
approved,total,residual = map(int,cert.groups())
assert approved+residual==total
assert f"{approved}/{total} sites Lean-certified" in (S/"verify.txt").read_text()
assert f"LEAN {approved}/{total}" in log("wasm")
assert f"{approved}/{total} CheckIr sites approved by Lean" in log("forced")
vectors=(S/"vectors.jsonl").read_bytes()
assert gzip.decompress(Path("oracle/vectors.jsonl.gz").read_bytes())==vectors
n=len(vectors.splitlines())
assert n == count("harvest","Rust vectors") == count("compare","native differential")
assert n == count("wasm-run","Wasm32 responses") == count("asan","forced responses")
assert "refusal and retry passed" in log("compare")
samples=list(map(int,log("sample").splitlines()[0].split()[3:]))
assert count("sample","passed")==len(samples)+4
assert "1/1 passed" in log("hinge")
ops=collections.Counter(json.loads(json.loads(v)[0])["op"] for v in vectors.splitlines())
assert {json.loads(json.loads(vectors.splitlines()[i])[0])["op"] for i in samples}==set(ops)
killed=count("mutations","mutations refused")
assert killed==log("mutations").count("mismatch vector")
original=check_tests("rust-release")
integrated=check_tests("integrate")
assert original=={"exact-route":40} and integrated=={"exact-route":40,"exact-core-route":22}
errors=[line for line in log("fullfail").splitlines() if line.startswith("[LSR")]
sizes=json.loads((S/"words.json").read_text())
over={i:w for i,w in enumerate(sizes) if w>1048576}
if errors:
    assert over and all(line.startswith("[LSR0102]") for line in errors)
else:
    assert log("fullfail").count("3-arm parity test")==((n+31)//32)
report={
    "crate":"exact-route", "exact3_pin":reference, "compiler_pin":pin,
    "host":platform.platform(), "command":"bash check.sh",
    "coverage":{"complete_source_files":5,"replayed_rust_test_files":3,
                "lines":4556,"cumulative_rung":1 if errors else 3},
    "rungs":{
        "1":{"passed":True,"commands":["bash oracle/build.sh","bash oracle/hinge.sh"],
             "targets":["native64","wasm32"],"lean_approved":approved,
             "lean_total":total,"lean_residual":residual,"hinge_cases":count("hinge","hinge cases")},
        "2":{"passed":not errors,"commands":[
            "cargo test --offline --locked --release -p exact-route -- --test-threads=3",
            "bash oracle/reference.sh","HARVEST_ONLY=1 python3 oracle/compare.py",
            "python3 oracle/compare.py","node oracle/wasm.js","bash oracle/forced.sh",
            "python3 oracle/replay.py all","python3 oracle/replay.py "+" ".join(map(str,samples)),
            "python3 oracle/mutate.py"],
            "rust_tests":original,"vector_seed":1038,"operations":ops,
            "vectors_sha256":hashlib.sha256(vectors).hexdigest(),"rust_vectors":n,
            "native_optimized":n,"forced_asan_ubsan":n,"wasm32":n,
            "three_arm_vectors":len(samples) if errors else n,
            "three_arm_k_tests":4,"mutations_refused":killed,
            "full_laser_test_error":errors[0] if errors else None,"oversize_words":over},
        "3":{"commands":["bash oracle/adapter/run.sh"],"integrated_tests":integrated,
             "integration_passed":True,"credited":not errors},
        "4":{"commands":[],"reviews":0,"credited":False}
    }
}
Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
print("Wrote evidence.json. Cumulative rung",report["coverage"]["cumulative_rung"])
