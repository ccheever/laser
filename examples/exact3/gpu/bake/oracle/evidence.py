"""Write evidence only after a whole successful run."""
from collections import Counter
import csv
import json
import os
from pathlib import Path
import platform
import re
import subprocess

from adapter.count import results
from sweep_counts import counts

s = Path(os.environ["S"])
tests = json.loads((s / "tests.json").read_text())
assert tests["ok"] and not tests["entry_errors"] and not tests["failed"]
assert len(tests["entries"]) == 1 and tests["entries"][0]["status"] == "complete"
assert tests["passed"] and len(tests["arms"]) == 3
approved, total = map(int, re.search(
    r"LEAN (\d+)/(\d+)", (s / "build.log").read_text()).groups())
assert f"{approved}/{total} Lean-certified" in (s / "abi/bake.rs").read_text()
residual = total - approved
assert 0 <= residual <= total
out = dict(host=platform.platform(), compiler=os.environ["K_PIN"], rust=os.environ["EXACT3_PIN"],
           rustc=subprocess.check_output(["rustc", "--version"], text=True).strip())
assert out["compiler"][:12] in (s / "abi/bake.rs").read_text().splitlines()[0]
assert "PROVED" in (s / "verify.log").read_text().splitlines()[0]
out["rung1"] = dict(
    verify="laser verify bake.lsrk --target=native64 --lean",
    command="laser build bake.lsrk --target=native64 --release --lean --emit-abi abi --static-lib libbake.a",
    manifest="bash oracle/manifest.sh",
    manifest_proof=(s/"gm-build.log").read_text().splitlines()[2].strip(),
    streaming_owner="laser build owned/streaming.lsrk --owner WordStream --release --lean --emit-abi stream --static-lib stream/libstreaming.a",
    owner="laser build owned/libraries.lsrk --owner Library --release --lean --emit-abi store --static-lib store/liblibraries.a",
    approved=approved, residual=residual,
    wasm="laser build bake.lsrk --target=wasm32 --release --lean --wasm-export laser_gb_coordinate")
vectors = Path("oracle/vectors").read_text().splitlines()
for path in sorted(Path("oracle/owned").glob("*.vectors")):
    vectors.extend(path.read_text().splitlines())
generated = {k:int(v) for k,v in (line.split() for line in (s/"generated").read_text().splitlines())}
assert generated and min(generated.values()) >= 1000000
seeds = (s / "seeds").read_text().splitlines()
assert seeds and len(vectors) < tests["passed"]
out["rung2"] = dict(
    commands=["cargo build --offline --locked --release -p exact-gpu-bake --features vulkan,naga/hlsl-out",
              "python3 oracle/link.py", "oracle > vectors && cmp vectors oracle/vectors",
              "python3 oracle/replay.py", "laser test replay.lsrk --json",
              "oracle <owned module>_vectors and oracle <owned module> 1000000",
              "oracle grammar 1000000", "oracle growth", "python3 oracle/profiles.py",
              "python3 oracle/coordinate_stage.py faults", "oracle scale", "oracle hlsl", "oracle generated 1000000", "python3 oracle/wasm.py",
              "laser build suite.lsrk --target=wasm32 --release --lean --wasm-export laser_gb_suite --wasm-ld-arg -zstack-size=1048576",
              "node oracle/wasm.js", "python3 oracle/seeds.py"],
    profiles=json.loads((s/'profiles').read_text()),
    growth=[dict(zip(('input_words','constants','components','output_words'), map(int,line.split())))
            for line in (s/'growth').read_text().splitlines()],
    generated=generated, vectors=len(vectors), cases_by_kind=Counter(line.split()[0] for line in vectors),
    tests=tests["passed"], private_tests=tests["passed"]-len(vectors), arms=tests["arms"],
    hlsl_generated=int((s / "hlsl").read_text()), coordinate_generated=int((s / "scale").read_text()),
    wasm_suite=tests["passed"], wasm_coordinate=int((s / "wasm-count").read_text()),
    seeded_refusals=len(seeds), refused=seeds)
out["archived_sweeps"] = dict(reproduce="bash oracle/sweeps.sh FILE.lsrk ...", files=counts(Path("oracle")))
assert min(out["rung2"][key] for key in ("coordinate_generated","hlsl_generated"))>=1000000
out["integration"] = results()
out["integration"]["manifest_bypass_refused"]=int(re.search(r"(\d+) failed;", (s/"manifest-bypass.log").read_text()).group(1))
assert out["integration"]["manifest_bypass_refused"]==1
out["integration"]["vulkan_transport_double_bytes"]=(s/"transport.bin").stat().st_size
out["integration"]["adapter_controls"] = json.loads((s/"owner-controls.json").read_text())
reading=json.loads((s/'reading.json').read_text())
out["integration"]["vulkan_reading"]=reading
assert reading["substitution_refused"]
controls=out["integration"]["adapter_controls"]
controls["entries"]+=1
controls["refused"]+=1
controls["names"].append("bake_vulkan_reading.main")
controls["bindings"]=sorted(set(controls["bindings"]+reading["calls"]))
bypass = (s / "bypass.log").read_text()
out["integration"]["bypass_refused"] = int(re.search(r"(\d+) failed;", bypass).group(1))
assert out["integration"]["bypass_refused"] == 2
out["rung3"] = dict(claimed=False, reason="Mixed adapter still uses the Rust shader compiler.")
with Path("coverage.csv").open() as f:
    rows = list(csv.DictReader(f))
rust = Path(os.environ["RUST_TREE"])
assert {r["rust_path"] for r in rows} == {
    str(p.relative_to(rust)) for p in (rust / "gpu/bake").rglob("*.rs")}
for row in rows:
    assert len((rust / row["rust_path"]).read_text().splitlines()) == int(row["rust_lines"]), row
    assert all(Path(f).is_file() for f in row["k_paths"].split())
out["coverage"] = dict(rows=len(rows), by_rung=Counter(r["rung"] for r in rows),
                       by_status=Counter(r["status"] for r in rows))
Path("evidence.json").write_text(json.dumps(out, indent=2) + "\n")
print(json.dumps(out))
