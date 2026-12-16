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
    commands.append(" ".join(map(str, cmd)).replace(laser, "laser").replace(str(work), "$WORK"))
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
    for name in ["../types.lsrk", "../shared/tree_digest.lsrk","../shared/unit_controls.lsrk"]:
        shutil.copy(name, work)
    (work/"inventory.lsrk").write_text(Path("../inventory/paths.lsrk").read_text().replace(", base_scalar, base_compare, base_whitespace",""))
    shutil.copy("../units/catalog.lsrk",work/"units.lsrk")
    lines = [s for f in Path("order").read_text().splitlines() for s in Path(f).read_text().splitlines()]
    imports={}
    for line in lines:
        if line.startswith('from "'):
            name,labels=line.split(" import ")
            imports.setdefault(name,[]).extend(labels.split(", "))
    source="".join(k+" import "+", ".join(dict.fromkeys(v))+"\n" for k,v in imports.items())
    source+="\n".join(s for s in lines if not s.startswith('from "'))+"\n"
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
    with (dst/"loop/src/receipt.rs").open("a") as f:
        f.write("\n"+Path("oracle/contract.rs").read_text())
    (dst/"loop/src/contract.json").write_text("[]")
    contract = work/"contract.json"
    contract.unlink(missing_ok=True)
    data = work/"rows.json"
    data.unlink(missing_ok=True)
    log = run(cargo+["--exact", "receipt_vectors","receipt::receipt_contract"], dst, env=environment(work,"oracle",LO_RECEIPT_ROWS=str(data),LO_CONTRACT=str(contract)))
    assert "2 passed" in log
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
    (work/"replay.lsrk").write_text(source)
    if write_only: return
    result = json.loads(run([laser, "test", "replay.lsrk", "--json"]))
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

if __name__=="__main__":
    source=stage()
    builds=build()
    if "build" in sys.argv: sys.exit()
    if "replay" not in sys.argv: capture()
    tests=replay(source)
    tests["wasm"]=int(run(["node","oracle/wasm.js",work/"receipts.wasm","oracle/vectors.json"],root))
    assert "mutation refused" in run([sys.executable,"-B","oracle/fault.py"],root)
    tests["mutants_refused"]=1
    report=dict(host=platform.platform(), compiler=os.environ["K_PIN"], rust=os.environ["EXACT3_PIN"],
                rustc=run(["rustc","--version"]).strip(), builds=builds, replay=tests, commands=commands)
    Path("evidence.json").write_text(json.dumps(report, indent=2)+"\n")
