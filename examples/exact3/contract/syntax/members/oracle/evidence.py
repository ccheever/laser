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

def pin(key):
    value = os.environ[key]
    assert re.fullmatch("[0-9a-f]{40}", value)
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

entries, routes = numbers("routes.log", r'(\d+) ABI entries, (\d+) runtime routes verified and Rust fallbacks rejected')
bodies, refused_bodies = numbers("controls.log", r'(\d+) adapter entries, (\d+) Rust fallbacks rejected')
assert bodies == refused_bodies > 0
profiles = {}
for checks in ("yes", "no"):
    args, cuts, boundaries = numbers(f"limits-{checks}.log",
        r'(\d+) argument checks, (\d+) caught splice states, (\d+) logical loan boundaries')
    profiles[checks] = dict(arguments=args, splice_states=cuts, logical_boundaries=boundaries)
(wide,) = numbers("adapted-wide.log", r'(\d+) wide answers')
assert digest("stock.bin") == digest("adapted.bin")
flow, covered = numbers("routes.log", r'(\d+) result probes across (\d+) routes')
assert covered == routes
generated, invalid = numbers("generated.log", r'(\d+) generated cases per text entry, (\d+) invalid bytes')
streamed, loans = numbers("stream.log", r'(\d+) streamed bytes across (\d+) K loans')
assert streamed > 2**32 and loans > 1
base = dict(re.findall(r'^(\S+) matches base snapshot (\d+)$', Path("base.log").read_text(), re.M))
assert base and digest(os.environ["LASER"]) == Path("laser.sha256").read_text().strip()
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
sweep, retained = {}, {}
records = []
for name in (src/'sources.txt').read_text().splitlines():
    with open(Path(name).with_suffix('.tsv')) as f:
        rows = list(csv.DictReader(f,delimiter='\t'))
    assert rows and all(r['result']=='refused' and r['file']==name for r in rows),name
    cached = Path(name).with_suffix('.retained')
    if cached.exists():
        assert cached.read_text().strip() == pin("K_PIN")
        retained[name] = len(rows)
    else:
        seeded, refused, timed, survived = numbers(Path(name).with_suffix(".log"),
            r'(\d+) seeded, (\d+) refused, (\d+) timed out, (\d+) SURVIVED')
        assert seeded == refused == len(rows) and timed == survived == 0
        sweep[name] = refused
    records.extend(rows)
with Path("mutations.tsv").open("w") as f:
    columns = ['file','line','class','was','became','result']
    writer = csv.DictWriter(f,columns,delimiter='\t',lineterminator='\n',extrasaction='ignore')
    writer.writeheader()
    writer.writerows(records)

from record import manifest
manifest()
reference = sum(rust_counts(Path('harvest.log').read_text()))
integrated = rust_counts(Path('integrated.log').read_text())
assert sum(integrated)>reference>0
assert digest("adapted.tsv")==digest("answers.tsv")
assert Path("compiler.txt").read_text().strip() == pin("K_PIN")
assert Path("rustc.txt").read_text() == subprocess.check_output(["rustc","--version"],text=True)
data = dict(
    compiler=pin("K_PIN"), exact3=pin("EXACT3_PIN"),
    laser_sha256=digest(os.environ["LASER"]), host=platform.platform(),
    rustc=Path("rustc.txt").read_text().strip(),
    module=digest("joined.lsrk"), vectors=digest(vectors),
    build=dict(rung=1,command="./check.sh build", targets=["native64","wasm32"],
               vendor=base, sources=len(json.loads(Path("joined.json").read_text())),
               lean_approved=approved, residual=sites-approved),
    replay=dict(rung=2,command="./check.sh (laser test cases.lsrk, node oracle/wasm.js)",
                tests=passed, wasm32=wasm, vectors=len(lines),
                streamed_bytes=streamed, stream_loans=loans,
                differential="./generated", inputs_per_text_entry=generated, invalid_bytes=invalid,
                rust_test_inputs=distinct, capture_calls=calls, rust_tests=reference,
                supplemental_schema_rows=len(lines)-len(Path("answers.tsv").read_bytes().splitlines())),
    mutations=dict(command="./check.sh (laser test negative.lsrk)", targeted_refused=faults,
                   negative_tests=negative,sweep_command="./check.sh sweep (kmutate --max 12 --seed 41)",
                   sweep_record=digest("sweep.json"), sweep_refused=sweep,
                   retained_refusals=retained, survived=0 if sweep else None),
    integrated=dict(rung=3,command="./check.sh (cargo test --offline --locked -p contract-syntax -p contract-validate)",
                    layouts=layouts,step_kinds=kinds,panic_checks=probes,
                    abi_entries=entries,runtime_routes=routes,stock_routes_absent=routes,
                    public_bodies=bodies, stock_fallbacks_rejected=refused_bodies,
                    overflow_checks=profiles, wide_answers=wide, wide_sha256=digest("stock.bin"),
                    result_probes=flow,probed_routes=covered,
                    contract_syntax=reference,contract_validate=sum(integrated)-reference,
                    adapter_driver="CS_ROUTES=adapted.routes ./adapted > adapted.tsv && cmp answers.tsv adapted.tsv && python3 oracle/routes.py verify",
                    answers_sha256=digest("answers.tsv")))
Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
