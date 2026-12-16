from target import environment
from pathlib import Path
import json, os, platform, shutil, subprocess, sys

root = Path.cwd()
work = Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"receipts"
work.mkdir(parents=True, exist_ok=True)
laser = os.environ["LASER"]
tree = Path(os.environ["RUST_TREE"]).resolve()
cargo = ["cargo", "test", "--offline", "--locked", "-p", "exact-loop", "--lib", "--"]
vectors = root/"oracle/vectors.json"
commands = []

def run(cmd, here=work, **kw):
    commands.append(" ".join(map(str, cmd)).replace(sys.executable,"python3").replace(str(tree),"$RUST_TREE").replace(laser, "laser").replace(str(work), "$WORK"))
    print(commands[-1], flush=True)
    p = subprocess.run(cmd, cwd=here, stdout=subprocess.PIPE, text=True, **kw)
    if p.returncode:
        print(p.stdout[-3000:])
        p.check_returncode()
    return p.stdout

def stage():
    version = max(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))
    for path in Path("vendor/base").glob("*.lsrk"):
        assert path.read_bytes() == (version/path.name).read_bytes()
        print(path, version.name)
        shutil.copy(path, work)
    for name in ["../types.lsrk", "../shared/tree_digest.lsrk","../shared/unit_controls.lsrk","../shared/unit_catalog.lsrk"]:
        shutil.copy(name, work)
    (work/"inventory.lsrk").write_text(Path("../inventory/paths.lsrk").read_text().replace(", base_scalar, base_compare, base_whitespace",""))
    shutil.copy("../units/catalog.lsrk",work/"units.lsrk")
    from join import joined
    source=joined()
    (work/"receipts.lsrk").write_text(source)
    return source

def overlay(kind="reference"):
    dst = work/kind
    run([sys.executable, "../oracle/overlay.py", dst, "bench"], root)
    (dst/"loop/build.rs").touch()
    (dst/"loop/src/lib.rs").touch()
    return dst

def capture():
    dst = overlay("oracle")
    with (dst/"loop/src/lib.rs").open("a") as f:
        f.write("\n"+Path("oracle/capture.rs").read_text())
    from adapter.named import fixture
    named = work/"named.json"
    named.unlink(missing_ok=True)
    with (dst/"loop/src/receipt.rs").open("a") as f:
        f.write("\n"+Path("oracle/contract.rs").read_text()+"\n"+fixture(dst/"loop/src"))
    (dst/"loop/src/contract.json").write_text("[]")
    (dst/"loop/src/named.json").write_text("[]")
    contract = work/"contract.json"
    contract.unlink(missing_ok=True)
    data = work/"rows.json"
    data.unlink(missing_ok=True)
    log = run(cargo+["--exact", "receipt_vectors","receipt::receipt_contract","receipt::named_contract"], dst, env=environment(work,"oracle",LO_RECEIPT_ROWS=str(data),LO_CONTRACT=str(contract),LO_NAMED=str(named)))
    assert "3 passed" in log
    if "record" in sys.argv: shutil.copy(named,"oracle/named.json")
    assert named.read_bytes()==Path("oracle/named.json").read_bytes()
    if "record" in sys.argv: shutil.copy(data, vectors)
    assert data.read_bytes()==vectors.read_bytes()
    expected=Path("oracle/contract.json")
    if "record" in sys.argv: shutil.copy(contract,expected)
    assert contract.read_bytes()==expected.read_bytes()

def literal(s):
    return 'b"' + ''.join('\\x%02x'%c for c in s.encode()) + '"'

def replay(source, write_only=False):
    rows = json.loads(vectors.read_text())
    for i,(value,digest) in enumerate(rows):
        n = 8+len(value.encode())
        source += f'''
pub fn test_lo_receipts_component_{i}() -> bool:
	facets fuel
	var w: FixedArray[u8,{n}]=fixed_new()
	var h: FixedArray[u8,64]=fixed_new()
	let need=lo_receipts_component(value: {literal(value)}, edit work: w.as_mut_slice(), edit hex: h.as_mut_slice())
	return need=={n} and h.as_slice().eq_at(0,b"{digest}")
'''
    from replay import all_tests
    source+=all_tests()
    if not write_only:
        from named_replay import vectors as named_vectors
        source+="".join(named_vectors())
    (work/"replay.lsrk").write_text(source)
    if write_only: return
    result = json.loads(run([laser, "test", "replay.lsrk", "--native-timeout-ms", "3600000", "--json"]))
    assert result["ok"] and result["entry_errors"]==0 and len(result["arms"])==3
    entry, = result["entries"]
    assert entry["status"]=="complete" and result["passed"]==source.count("pub fn test_lo_receipts_")
    return dict(tests=result["passed"], arms=result["arms"])

def build():
    results = {}
    for name, args in [("native", ["--static-lib","libreceipts.a","--emit-abi","abi"]),
                       ("wasm32", ["--target=wasm32","-o","receipts.wasm"])]:
        b = json.loads(run([laser,"build","receipts.lsrk","--release","--lean",*args,"--json"]))
        assert b["ok"] and b["verification_mode"]=="lean4"
        results[name]=dict(approved=b["lean_approved"], residual=b["lean_total"]-b["lean_approved"])
    return results

def provenance():
    version=run([laser,"--version"]).strip()
    assert "git="+os.environ["K_PIN"] in version
    rustc=run(["rustc","--version"]).strip()
    import tomllib
    toolchain=tomllib.loads((tree/"rust-toolchain.toml").read_text())["toolchain"]["channel"]
    assert rustc.startswith("rustc "+toolchain+" ")
    run(["rustc","-O","../inventory/oracle/unicode.rs","-o",work/"unicode"],root)
    assert run(["./unicode"]).strip().replace("LO_INVENTORY_HIDDEN","LO_RECEIPTS_HIDDEN") in Path("parts.lsrk").read_text()
    return dict(host=platform.platform(),compiler=os.environ["K_PIN"],laser=version,
                rust=os.environ["EXACT3_PIN"],rustc=rustc,commands=commands)

def differential(source):
    from generated import generated
    tests=replay(source)
    tests["wasm_components"]=int(run(["node","oracle/wasm.js",work/"receipts.wasm","oracle/vectors.json"],root))
    trial=(work/"replay.lsrk").read_text().replace("pub fn test_lo_receipts_","@export_abi\npub fn test_lo_receipts_")
    (work/"trial.lsrk").write_text(trial)
    run([laser,"build","trial.lsrk","--dev","--lean","--target=wasm32","-o","trial.wasm"])
    run(["node",root/"oracle/mutant.js",str(tests["tests"])])
    commands[-1]=commands[-1].replace(str(root)+"/","$GROUP/")
    tests["wasm_tests"]=tests["tests"]
    assert "mutation refused" in run([sys.executable,"-B","oracle/fault.py"],root)
    tests["component_faults_refused"]=1
    tests["generated_native"]=generated("record" in sys.argv)
    return tests

if __name__=="__main__":
    sys.modules["check"]=sys.modules[__name__]
    source=stage()
    builds=build()
    if "build" in sys.argv: sys.exit()
    report=provenance()
    report["builds"]=builds
    if "replay" not in sys.argv: capture()
    report["replay"]=differential(source)
    if "replay" in sys.argv or "vectors" in sys.argv:
        (work/"differential.json").write_text(json.dumps(report,indent=2)+"\n")
        print(report["replay"])
        sys.exit()
    from named_sweep import sweep
    from integrate import launch
    from adapter_cases import controls,originals
    report["sweeps"]=sweep()
    assert report["sweeps"]["counts"]["named.lsrk"]["survived"]==0,report["sweeps"]
    from edges import verify
    (work/"counterexamples").mkdir(exist_ok=True)
    shutil.copy(work/"unit_catalog.lsrk",work/"counterexamples")
    report["edges"]=verify()
    binary,dst=launch()
    report["adapter"]=controls(binary,dst)
    report["comparison"]=originals(binary,dst)
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
    assert not report["edges"]["unresolved"],report["edges"]
    assert not report["comparison"]["regressions"],report["comparison"]["regressions"]
