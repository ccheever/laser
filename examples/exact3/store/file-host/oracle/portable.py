"""Extra, non-optimized wasm32 replay of the arena-free K sources."""
import gzip
import hashlib
import json
import os
from pathlib import Path
import re

os.environ.setdefault("RUST_TREE", os.environ["CARGO_TARGET_DIR"])
out = Path(os.environ["CARGO_TARGET_DIR"])/"file_host_wasm"
out.mkdir(parents=True, exist_ok=True)
os.environ["CARGO_TARGET_DIR"] = str(out)
import run
import replay


def check():
    raw = run.sources()
    excluded = ["vendor/faults/types.lsrk", "vendor/faults/disk.lsrk", "core/model.lsrk"]
    for path in excluded:
        body = Path(path).read_text()
        assert raw.count(body)==1
        raw = raw.replace(body, "")
    fixture = Path("oracle/vectors.txt").read_text().splitlines()
    extra = Path("core/oracle/vectors.txt").read_text().splitlines()
    with gzip.open("oracle/service.txt.gz", "rt") as stream:
        rows = fixture + extra + [s.split(" ",1)[1] for s in stream.read().splitlines()]
    kept = [s for s in rows if not s.startswith("model ")]
    assert len(kept) < len(rows)
    cases = replay.tests(kept)
    model = Path("core/oracle/model.lsrk").read_text()
    assert cases.count(model)==1
    code = raw + "\n" + cases.replace(model, "")
    tests = re.findall(r"^pub fn (test_fh_\w+)\(",code,re.M)
    assert len(set(tests))==len(tests)>0
    (run.work/"portable.lsrk").write_text(code)
    (run.work/"tests.json").write_text(json.dumps(tests))

    result.update(sources=[p for p in run.evidence["sources"] if p not in excluded],
                  excluded_sources=excluded, excluded_model_rows=len(rows)-len(kept),
                  vectors=len(kept), build="wasm32 freestanding -O0",
                  sha256=hashlib.sha256(Path("types.lsrk").read_bytes()+code.encode()).hexdigest())
    run.run("portable", run.laser, "build", "portable.lsrk", "--lean", "--target=wasm32")
    output = run.run("portable", "node", Path("oracle/portable.cjs").resolve())
    report = json.loads(output)
    assert report["passed"] == len(tests)
    result.update(report)
    print("Arena-free wasm32 replay",len(tests),"tests,",len(kept),"rows")


evidence = {key:run.evidence[key] for key in ("compiler_pin","compiler_sha256","rust_pin","host")}
result = run.evidence["portable"] = evidence["portable"] = dict(commands=[])
try:
    check()
except Exception as e:
    evidence["failure"] = str(e)
    raise
finally:
    Path("wasm.json").write_text(json.dumps(evidence,indent=2)+"\n")
