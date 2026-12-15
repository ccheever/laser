"""Publish evidence only after the release, replay, mutations and integrations."""
import csv
import gzip
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess

src = Path(__file__).resolve().parents[1]

def pin(key, filename):
    value = os.environ.get(key)
    path = Path(os.environ.get("KPORT","."))/filename
    if path.is_file():
        observed = path.read_text().strip()
        assert not value or observed == value, "pin changed during run"
        value = observed
    assert value and re.fullmatch("[0-9a-f]{40}",value)
    return value

def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def numbers(path, pattern):
    match = re.search(pattern, Path(path).read_text())
    assert match, path
    return tuple(map(int,match.groups()))

def parity(path):
    passed, total = numbers(path, r'(\d+)/(\d+) passed')
    assert passed == total
    return total

def rust_counts(log):
    return [int(n) for n in re.findall(r'test result: ok. (\d+) passed; 0 failed; 0 ignored;',log)]

layouts, kinds = numbers("adapted.log", r'(\d+) layouts, (\d+) step kinds')
(probes,) = numbers("panics.log", r'(\d+) expected panics')
passed = parity('parity.log')
negative = parity('negative.log')
approved, sites = numbers('verify.log', r'(\d+)/(\d+) sites Lean-certified')
(wasm,) = numbers('wasm-run.log',r'(\d+) wasm32 cases passed')
assert wasm == passed
(faults,) = numbers('faults.txt',r'(\d+) targeted faults')
calls, distinct = numbers('harvest.txt',r'(\d+) calls (\d+) unique projections')
vectors = src/"oracle/vectors.tsv.gz"
lines = gzip.decompress(vectors.read_bytes()).splitlines()
sweep = {}
records = []
for name in (src/'sources.txt').read_text().splitlines():
    with open(Path(name).with_suffix('.tsv')) as f:
        rows = list(csv.DictReader(f,delimiter='\t'))
    assert rows and all(r['result']=='refused' and r['file']==name for r in rows),name
    sweep[name] = len(rows)
    records.extend(rows)
with Path("mutations.tsv").open("w") as f:
    columns = ['file','line','class','was','became','result']
    writer = csv.DictWriter(f,columns,delimiter='\t',lineterminator='\n',extrasaction='ignore')
    writer.writeheader()
    writer.writerows(records)

reference = sum(rust_counts(Path('harvest.log').read_text()))
integrated = rust_counts(Path('integrated.log').read_text())
assert sum(integrated)>reference>0
assert digest("adapted.tsv")==digest("answers.tsv")
assert Path("compiler.txt").read_text().strip() == pin("K_PIN","compiler-pin")
assert Path("rustc.txt").read_text() == subprocess.check_output(["rustc","--version"],text=True)
data = dict(
    compiler=pin("K_PIN","compiler-pin"), exact3=pin("EXACT3_PIN","exact3-pin"),
    laser_sha256=digest(os.environ["LASER"]), host=platform.platform(),
    rustc=Path("rustc.txt").read_text().strip(),
    module=digest("joined.lsrk"), vectors=digest(vectors),
    build=dict(rung=1,command="./check.sh build", targets=["native64","wasm32"],
               sources=len(json.loads(Path("joined.json").read_text())),
               lean_approved=approved, residual=sites-approved),
    replay=dict(rung=2,command="./check.sh (laser test cases.lsrk, node oracle/wasm.js)",
                tests=passed, wasm32=wasm, vectors=len(lines),
                rust_test_inputs=distinct, capture_calls=calls, rust_tests=reference,
                supplemental_schema_rows=len(lines)-len(Path("answers.tsv").read_bytes().splitlines())),
    mutations=dict(command="./check.sh (laser test negative.lsrk)", targeted_refused=faults,
                   negative_tests=negative,sweep_command="./check.sh sweep (kmutate --max 12 --seed 41)",
                   sweep_refused=sweep,survived=0),
    integrated=dict(rung=3,command="./check.sh (cargo test --offline --locked -p contract-syntax -p contract-validate)",
                    layouts=layouts,step_kinds=kinds,panic_checks=probes,
                    contract_syntax=reference,contract_validate=sum(integrated)-reference,
                    adapter_driver="./adapted > adapted.tsv && cmp answers.tsv adapted.tsv",
                    answers_sha256=digest("answers.tsv")))
Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
