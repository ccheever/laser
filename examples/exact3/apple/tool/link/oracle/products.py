"""Compare each device bundle from the linked run with a same-tree Rust rebuild."""
import hashlib
import json
import os
from pathlib import Path
import time
import integrate

def snapshot(since, until):
    root = integrate.tree / "target/skelios"
    result = {}
    for path in sorted(root.glob("device-*-core*-release/product.json")):
        if not since <= path.stat().st_mtime_ns <= until:
            continue
        row = json.loads(path.read_bytes())
        bundle = Path(row["bundle"])
        binary = Path(row["executable"])
        assert bundle.parent == path.parent and binary.parent == bundle
        assert binary.stat().st_size == row["executable_bytes"]
        assert since <= binary.stat().st_mtime_ns <= until
        files = {str(p.relative_to(bundle)): hashlib.sha256(p.read_bytes()).hexdigest()
                 for p in sorted(bundle.rglob("*")) if p.is_file()}
        result[path.parent.name] = dict(executable_bytes=row["executable_bytes"],
                                        bundle_bytes=row["bundle_bytes"], files=files)
    return result

def compare(body):
    work = integrate.work
    proof = json.loads(Path("evidence.json").read_text())
    assert proof["source_sha256"] == hashlib.sha256(body.encode()).hexdigest()
    assert proof["exact3_pin"] == os.environ["EXACT3_PIN"]
    linked = proof["rung3"]["tests"]["device_core"]
    assert linked["passed"] + linked["failed"] == 2
    previous=json.loads(Path("products.json").read_text())
    assert all(previous[k]==proof[k] for k in ["source_sha256","compiler_pin","exact3_pin"])
    overlay=previous["adapter_products"]
    assert overlay, "run the linked product tests first"
    assert not (integrate.tool / "build.rs").exists()
    for rel in ["src/build/paths.rs", "src/build/swift_link.rs", "tests/product_paths.rs"]:
        assert (integrate.tool/rel).read_bytes() == (integrate.source/rel).read_bytes()
    start = time.time_ns()
    stock = integrate.suite("stock_core", "exact-apple-tool", ["--test","product_paths"],
                            ["--ignored","on_the_core_"])
    reference = snapshot(start, time.time_ns())
    if not integrate.matched({"core":linked,"stock_core":stock}) or not report(proof,linked,stock,overlay,reference):
        raise SystemExit(1)

def report(proof,linked,stock,overlay,reference):
    matches = {k: k in overlay and overlay[k] == reference.get(k)
               for k in sorted(overlay.keys() | reference.keys())}
    data = dict(source_sha256=proof["source_sha256"], compiler_pin=proof["compiler_pin"],
                exact3_pin=proof["exact3_pin"], linked=linked, stock=stock,
                adapter_products=overlay, rust_products=reference, identical=matches)
    Path("products.json").write_text(json.dumps(data, indent=2)+"\n")
    print(matches)
    return len(matches)==4 and all(matches.values())
