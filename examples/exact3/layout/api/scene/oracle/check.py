"""Join the agreed owners and check the scene library against the pinned API."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import csv
import hashlib
import json
import lzma
import os
from pathlib import Path
import platform
import re
import sys

here = Path.cwd()
sys.path.insert(1, str(here.parent / "oracle"))
from run import LASER, RUST, SOURCES, build, join, run, rust, verify
from groups import production, names
from compile import library
from harvest import collect
from offline import checkout
from vendor import check as vendor_check
from integrate import integrate
import mutations
import replay

out = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "scene"
os.environ["TMPDIR"] = str(out)
def compiler_pin():
    pin = os.environ.get("K_PIN") or os.environ["LASER_PIN"]
    assert re.fullmatch("[0-9a-f]{40}", pin)
    if os.environ.get("KPORT"):
        marker = Path(os.environ["KPORT"]) / "compiler-pin"
        if marker.is_file():
            assert marker.read_text().strip() == pin, "compiler changed, refresh the environment"
    return pin


paths = [*SOURCES, *production("lists"), *production("graph"), *production("scene")]
names(paths)
prod = join(paths[len(SOURCES):])
os.chdir(here)
src = out / "scene.lsrk"
src.write_text(prod)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def scope():
    with open("coverage.csv") as f:
        rows = list(csv.DictReader(f))
    assert len({r["rust_path"] for r in rows}) == len(rows) == 7
    hashes = {}
    for r in rows:
        path = r["rust_path"]
        data = (RUST / path).read_bytes()
        assert data.count(b"\n") == int(r["rust_lines"]), path
        hashes[path] = digest(data)
        for k in r["k_paths"].split():
            assert Path(k).is_file()
    return hashes


def check(e):
    snapshots = Path(os.environ.get("BASE_SNAPSHOTS", here.parents[2]/"base/snapshot"))
    e["base"] = vendor_check(snapshots=snapshots)
    mode = sys.argv[1:]
    assert mode in ([], ["build"], ["bench"], ["adapter"], ["mutate"], ["seeded"])
    if mode == ["mutate"]:
        from sweep import scan
        only = os.environ.get("SCENE_MUTATE_FILES", "").split() or None
        scan(out, prod, compiler_pin(), only)
        return
    e["rung1"] = dict(commands=[
        "laser verify scene.lsrk --target={native64,wasm32} --lean --json",
        "laser build scene.lsrk --target=native64 --release --lean --static-lib libscene.a --emit-abi . --json",
        "laser build scene.lsrk --target=wasm32 --release --lean -o scene.wasm --json"])
    for target in ("native64", "wasm32"):
        e["rung1"][target] = verify(src, target)
    build(src, "wasm32", ["-o", out / "scene.wasm"])
    if mode == ["build"]:
        build(src, "native64", ["--static-lib", out/"libscene.a", "--emit-abi", out])
        return
    bindings = library(src, out, build, run, out)
    if mode == ["adapter"]:
        integrate(out, bindings, True)
        return
    if mode == ["seeded"]:
        from seeded import seeded
        e["seeded"] = seeded(prod, src, out, build, run, library)
        return
    flags = rust(checkout(RUST, out/"reference"), env=dict(os.environ, CARGO_PROFILE_RELEASE_LTO="false"))
    if mode == ["bench"]:
        from bench import bench
        bench(out, bindings, run, RUST, flags)
        return
    e["scope"] = scope()
    roots, vectors = collect(out, RUST, flags)
    raw = json.dumps(vectors, separators=(",", ":")).encode()
    assert raw == lzma.decompress(Path("oracle/vectors.xz").read_bytes()), "stock vectors changed"
    assert roots == Path("oracle/roots.txt").read_text().splitlines()
    # Protect 64-bit words from the JavaScript Number conversion.
    wire = out / "wasm-input.json"
    wire.write_text(re.sub(r'\b(\d{16,})\b', r'"\1"', raw.decode()))
    wasm = int(run("node", here / "oracle/wasm.mjs", out / "scene.wasm", wire, capture=True))
    assert wasm == sum(v[0] in [0, 1, 2] for v in vectors)
    from audit import audit
    e['runtime'] = audit(out)
    source, counts = replay.tests(vectors)
    tests = prod + Path("oracle/replay.lsrk").read_text() + source
    tests += Path("oracle/private.lsrk").read_text() + replay.root_tests(roots)
    tests += Path("oracle/fault.lsrk").read_text()
    tests += Path("oracle/regressions.lsrk").read_text()
    tests += Path("oracle/protocol.lsrk").read_text()
    test = out / "replay.lsrk"
    test.write_text(tests)
    # The Rust overlay and the K replays consume the same immutable
    # native library and use distinct scratch paths.
    with ThreadPoolExecutor(max_workers=1) as pool:
        suites = pool.submit(integrate, out, bindings)
        confirm(e, test, tests, raw, vectors, roots, wasm, counts, suites)


def confirm(e, test, tests, raw, vectors, roots, wasm, counts, suites):
    result = json.loads(run(LASER, "test", test, "--json", capture=True))
    print(result)
    assert result["ok"] and not result["failed"] and result["passed"] == tests.count("pub fn test_la_")
    assert set(result["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
    e["rung2"] = dict(commands=[
        "CARGO_PROFILE_RELEASE_LTO=false cargo build --release --offline --locked -p exact-layout --message-format=json",
        "rustc --edition=2024 -Copt-level=3 -Cpanic=abort -Ccodegen-units=1 --extern exact_layout=<rlib> observe.rs -o observe",
        "./observe", "node oracle/wasm.mjs scene.wasm wasm-input.json", "laser test replay.lsrk --json",
        "laser test mutated.lsrk (each seeded copy must return false on every arm)"],
        vectors_sha256=digest(raw), vectors=dict(zip(["canonical","receipt","line","space","publication","fresh_walk","absolute_boxes","apply_receipt","geometry"],
        [Counter(v[0] for v in vectors)[i] for i in range(9)])), elastic_replays=counts[9], roots=len(roots), wasm32=wasm,
        vector_tests=sum(counts.values())+len(roots), private_tests=result["passed"]-sum(counts.values())-len(roots), test=result)
    e["rung2"]["mutations"] = mutations.check(LASER, out, prod, tests)
    e["rung2"]["mutations_rejected"] = e["rung2"]["mutations"]["rejected"]
    # The kmutate sweep is not rerun: its tables name the hashes they were
    # computed on, and these must equal the current ones.
    from ledger import verify
    files = [Path(p) for p in Path("SOURCES").read_text().split()]
    suffix = "\n".join(p.read_text() for p in files)
    e["rung2"]["sweep"] = verify(prod[:-len(suffix)], compiler_pin())
    commands = [
        "rustc --edition=2024 --crate-type=rlib --crate-name=scene_k -Copt-level=3 scene.rs -Lnative=. -lstatic=scene"]
    results = suites.result()
    if "not_run" not in results[1]:
        commands.extend([
        "clang --target=wasm32-unknown-unknown -ffreestanding -DLASER_FREESTANDING -ffp-contract=off -std=c11 -O3 -c scene.c -o wasm/scene.o",
        "llvm-ar rcs wasm/libscene.a wasm/scene.o",
        "repeat binding build for wasm32-unknown-unknown using wasm/libscene.a"])
    e["rung3"] = dict(commands=commands, suites=results)


evidence = dict(exact3=os.environ["EXACT3_PIN"],
                laser=compiler_pin(), rustc=run("rustc","--version",capture=True).strip(),
                host=platform.platform(),
                sources=paths, joined_sha256=digest(prod.encode()), complete=False)
try:
    check(evidence)
    assert compiler_pin() == evidence["laser"], "compiler changed during check"
    evidence["complete"] = True
finally:
    if not sys.argv[1:]:
        report = json.dumps(evidence, indent=2)+"\n"
        # The check never writes into the source tree. Compare this scratch
        # report with the committed evidence.json by hand.
        (out / "evidence.json").write_text(report)
        print("Evidence written to", out / "evidence.json")
