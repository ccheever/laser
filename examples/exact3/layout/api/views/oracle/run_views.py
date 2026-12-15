"""Rebuild stock vectors, verify both targets and exercise the stock suites."""
from common import *
from collect import collect
from integrate import prepare
from tapes import projections, projection_tests, pack
from mutations import mutate
import hashlib
import lzma

pin = Path(os.environ["KPORT"])/"compiler-pin" if "KPORT" in os.environ else Path("../oracle/compiler-pin")
e = {"rust":"fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
     "compiler":pin.read_text().strip(), "host":platform.platform()}

def digest(data):
    return hashlib.sha256(data).hexdigest()

def build():
    prod = OUT/"views.lsrk"
    prod.write_text(source("oracle/scroll.lsrk"))
    e["rung1"] = {
        "source_sha256":digest(prod.read_bytes()),
        "commands":["laser verify views.lsrk --target={native64,wasm32} --lean --json",
                    "laser build views.lsrk --target=native64 --release --lean --emit-abi . --static-lib libviews.a --json",
                    "laser build views.lsrk --target=wasm32 --release --lean -o views.wasm --json"]}
    for target,flags in [("native64",["--emit-abi",OUT,"--static-lib",OUT/"libviews.a"]),
                         ("wasm32",["-o",OUT/"views.wasm"])]:
        e["rung1"][target] = lead.verify(prod,target)
        lead.build(prod,target,flags)

def compare(name, data):
    assert data == lzma.decompress(Path(f"oracle/{name}.xz").read_bytes()), name+" changed"
    (OUT/f"{name}.bin").write_bytes(data)
    return digest(data)

def differential():
    e["stock"] = suite(RUST,"exact-layout",{})
    observed = collect(HERE,OUT,suite)
    assert e["stock"]["passed"] == observed["passed"]
    flags = lib(RUST,{})
    values = generate("stock",flags)
    scenes = generate("stock",flags,"scenes")
    work,env = prepare()
    flags = lib(work,env)+[f"-Ldependency={OUT}"]
    assert generate("adapter",flags) == values
    path = OUT/"replies.bin"
    path.write_bytes(b"")
    assert generate("adapter",flags,"scenes",{**os.environ,"LA_REPLIES":str(path)}) == scenes
    tape = path.read_bytes()
    hashes = {name:compare(name,data) for name,data in
              [("values",values),("scenes",scenes),("tape",tape)]}
    cases,counts = projections(scenes,tape)
    (OUT/"projections.bin").write_bytes(b"".join(pack([len(data),cap])+data for cap,data in cases))
    tests,ops = replay(values)
    body = probe()
    test = OUT/"replay.lsrk"
    test.write_text(body+tests+projection_tests(cases))
    report = json.loads(run(LASER,"test",test,"--json",capture=True))
    assert report["ok"] and not report["failed"]
    assert report["passed"] == tests.count("fn test_")+len(cases)+1
    assert set(report["arms"]) == {"native-o3","native-asan-ubsan","pilot"}
    print("Three-arm replay",report["passed"])
    p = OUT/"probe.lsrk"
    p.write_text(body)
    lead.build(p,"wasm32",["-o",OUT/"probe.wasm"])
    run("node",HERE/"oracle/wasm.mjs",OUT/"probe.wasm",OUT/"values.bin",OUT/"projections.bin")
    e["rung2"] = {
        "commands":["cargo build --offline --locked -p exact-layout --message-format=json",
                    "rustc --edition=2021 --extern exact_layout=<rlib> oracle/{make,scenes}.rs with Cargo dependency paths",
                    "stock_make and stock_scenes < inputs.txt, then adapter_make and LA_REPLIES=replies.bin adapter_scenes",
                    "laser test replay.lsrk --json",
                    "laser build {probe,mutant}.lsrk --target=wasm32 --release --lean -o module.wasm --json",
                    "node oracle/wasm.mjs module.wasm values.bin projections.bin"],
        "observed":observed,"sha256":hashes,"values":sum(ops.values()),"ops":ops,
        "projections":len(cases),"projection_kind_status":counts,
        "wasm32":{"values":sum(ops.values()),"projections":len(cases),"protocol":1},
        "laser_test":{k:report[k] for k in ("passed","failed","arms")}}
    return work,env

def main():
    build()
    if sys.argv[1:]==["build"]:return
    if sys.argv[1:]==["bench"]:
        from views_bench import bench
        return bench()
    if sys.argv[1:]:raise SystemExit("usage: ./check.sh [build|bench]")
    e["rustc"]=run("rustc","--version",cwd=RUST,capture=True).strip()
    e["node"]=run("node","--version",capture=True).strip()
    work,env = differential()
    rejected=mutate()
    e["rung2"].update(mutations=rejected,mutations_rejected=len(rejected))
    suites=[suite(work,p,env) for p in ("exact-layout","exact-layout-flex")]
    assert suites[0]["passed"] == e["stock"]["passed"]
    e["rung3"]={
        "commands":["rustc --edition=2021 --crate-type=rlib --crate-name=views_k -Copt-level=3 views.rs -Lnative=. -lstatic=views -o libviews_k.rlib",
                    "clang --target=wasm32-unknown-unknown -ffreestanding -DLASER_FREESTANDING -ffp-contract=off -std=c11 -O3 -c views.c -o views.o",
                    "llvm-ar rcs libviews.a views.o and repeat binding build for wasm32-unknown-unknown",
                    "oracle/integrate.py sets target-specific --extern for the scratch workspace"],
        "adapter_generators_match":True,"suites":suites}
    Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")
    print("Rung 3",sum(s["passed"] for s in suites),"tests")

if __name__=="__main__":
    main()
