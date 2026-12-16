"""Drive the simulator test's releases through the real store, without sockets."""
from pathlib import Path
import hashlib, re

def extract(root, examples):
    src=(root/"apple/tool/tests/delivery_simulator.rs").read_text()
    def part(a,b):
        return src[src.index(a):src.index(b,src.index(a))]
    code=part("use exact_delivery::host::SignedUpdateMetadata;", "use std::io::")
    code+=part("const DOMAIN:", "const OPTIONS:")+part("fn sha256(", "/// A loopback origin:")
    code+=part("fn plan(", "/// Hello with")
    code+=part("    fn forget_attempt(", "    /// Milliseconds").replace("&self", "store: &std::path::Path").replace("self.store()", "store")
    code+='fn run(seed: &str) -> Value {\n    let base = 2_000_000_000u64;\n'
    code+=part("    let keys = Keys::new();", "    let origin = Origin::start(")
    code+="""
    let time_floor=base;
    let root_text=keys.root(base);
    let origin="http://127.0.0.1:49152/metadata.json";
"""
    code+=part("    let bootstrap = json!", "    fs::write(app.join(")
    (examples/"distribution_journey.rs").write_text(code+Path("oracle/journey.rs").read_text())

def tests(rows):
    boot=Path("vendor/delivery/boot.lsrk").read_text()
    # The lead's isolated copy contains apple/tool and base only.
    assert hashlib.sha256(boot.encode()).hexdigest()=="6f2ea368b495fdfd8681f6034e5f00d824c59f256872b2e8bb858e36c52902a6"
    peer=Path("../../../delivery/boot.lsrk")
    if peer.is_file(): assert peer.read_text()==boot
    yield "\n"+re.sub(r"^(?:  )+",lambda m:"\t"*(len(m[0])//2),boot,flags=re.M)
    yield "\n"+Path("oracle/journey.lsrk").read_text()
    for seed, launches in rows:
        name=seed.replace("-", "_")
        case=f"""
pub fn test_launch_{name}() -> bool:
\tvar state: FixedArray[u64,3]=fixed_new()
\tvar attempt: FixedArray[u64,6]=fixed_new()
"""
        for active,pixel,healthy,activation,forget,why in launches:
            case+=("\tif not at_distribution_launch(edit state: state.as_mut_slice(),edit attempt: attempt.as_mut_slice(),"
                   f"pixel: {pixel},healthy: {healthy},forget: {forget},activate: {activation},expected: {active},"
                   f"quarantined: {why=='Quarantined'}): return false\n").lower()
        yield case+"\treturn true\n"
