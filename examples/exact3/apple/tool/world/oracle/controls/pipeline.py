"""Compare the native request driver with the original Rust archive builder.

Called after a fresh harvest. The only fake processes are local recorders.
The unchanged observation functions are compiled a second time, with the
three world modules replaced by the same adapter used by Cargo.
"""
import json
import os
import re
import hashlib
from pathlib import Path
import recorder
import shutil
import subprocess

work = Path(os.environ["TMPDIR"]).resolve()
root = Path(os.environ["RUST_TREE"]).resolve()
env = dict(os.environ, CARGO_PROFILE_RELEASE_PANIC="unwind",
           CARGO_MANIFEST_DIR=str(root / "apple/tool"))
cargo = ["cargo", "build", "--release", "--offline", "--locked",
         "-p", "tempfile", "-p", "toml", "-p", "serde_json", "--message-format=json"]
output = subprocess.check_output(cargo, cwd=root, text=True, env=env)
libs = {}
for line in output.splitlines():
    entry = json.loads(line)
    for lib in entry.get("filenames", []):
        if lib.endswith(".rlib"):
            libs[entry["target"]["name"]] = Path(lib)

# Preserve the observed Rust answers before replacing the module in scratch.
env.update(PATH=str(work / "recorders"))
for key in ("CARGO_ENCODED_RUSTFLAGS", "RUSTFLAGS"):
    env.pop(key, None)

def observe(skip=None):
    trial = env if skip is None else dict(env, WORLD_OMIT=skip)
    run = subprocess.run(["./reference", "subject::harvest", "harvest_target", "--nocapture",
                          "--test-threads=1"], cwd=work, text=True, env=trial, capture_output=True,
                         timeout=120)
    out = run.stdout
    if skip is not None and "OMITTED " + skip not in run.stderr:
        raise ValueError("bypass never reached " + skip)
    if run.returncode or "5 passed; 0 failed" not in out:
        if skip is not None and run.returncode == 101 and "test result: FAILED" in out:
            return None
        raise ValueError(out[-800:] + run.stderr[-800:])
    return sorted(s.split("VECTOR", 1)[1] for s in out.splitlines() if "VECTOR" in s)


rust = observe()
src = work / "apple/tool/src/build"
adapter = Path("oracle/adapter")
for item in ("world_audit.rs", "bridge.rs", "world_target.rs"):
    shutil.copyfile(adapter / item, src / item)

# Inject a refused call in scratch before entering the generated ABI.
# Requiring each named fault to fire catches a replacement Rust answer
# even when it gives the right bytes on the comparison run.
calls = """app_contacts archive artifact assembled attach audit bake bake_manifest
bake_target borrow bundle capture cargo contacts declared exports filename flags
header hooks inspect ld link lookup markers meta metadata paths platform ranges
refusal resolve source stage symbols table verify versions walk""".split()
required = ["at_world_" + name for name in calls] + ["at_build_target_world_archive"]
bindings = (work / "abi/world.rs").read_text()
for name in required:
    guard = ('    if std::env::var("WORLD_OMIT").as_deref() == Ok("' + name + '") {\n'
             '        eprintln!("OMITTED ' + name + '");\n'
             '        return Err(LaserError::OverflowTrap);\n    }\n')
    marker = "    let st = unsafe { laser_" + name + "("
    if bindings.count(marker) != 1:
        raise ValueError("unrecognized generated binding " + name)
    bindings = bindings.replace(marker, guard + marker)
(src / "bindings.rs").write_text(bindings)
# The original private observer accepts borrowed headers. Borrow the
# owned answers only through the comparison, without a Rust static cache.
extra = """
fn contact_header() -> String {
    k::as_text(k::bytes(|d| k::at_world_header(2,d)).unwrap())
}
fn session_bridge_header() -> String {
    k::as_text(k::bytes(|d| k::at_world_header(1,d)).unwrap())
}
"""
observer = Path("oracle/observe.rs").read_text()
for name in ("header", "session_bridge_header", "contact_header"):
    observer = observer.replace("        " + name + "(),", "        &*" + name + "(),")
observer = observer.replace("push_str(contact_header())", "push_str(&contact_header())")
(src / "world.rs").write_text((adapter / "world.rs").read_text() +
                              (adapter / "archive.rs").read_text() + extra + observer)

# Keep the same isolated child and the exact manifest observations as
# the unmodified target, changing only the child's ABI to receive K rows.
ref = (work / "reference.rs").read_text()
ref = ref.replace('#[path = "build/world_target.rs"]', '#[path = "apple/tool/src/build/world_target.rs"]')
ref = ref.replace("mod world {", "mod world {\n    pub(super) use super::subject::k;")
ref = ref.replace("fn build_archive_with_options(", "fn archive_from_pairs(")
ref = ref.replace("w: &BTreeMap<String, String>,", "w: &k::Storage,")
ref = ref.replace("assert!(!w.is_empty())", "assert!(!w.lend().is_empty())")
(work / "reference.rs").write_text(ref)
cmd = ["rustc", "-L", "native=.", "-l", "static=world", "--edition=2021",
       "-O", "--test", "reference.rs"]
cmd.extend(recorder.flags())
for directory in sorted({p.parent for p in libs.values()}):
    cmd.extend(["-L", "dependency=" + str(directory)])
for name in ["toml", "serde_json", "tempfile"]:
    cmd.extend(["--extern", name + "=" + str(libs[name])])
subprocess.run(cmd, cwd=work, env=dict(env, PATH=os.environ["PATH"]), check=True)
linked = observe()
if linked != rust:
    from collections import Counter
    for sign, diff in [("missing", Counter(rust)-Counter(linked)), ("extra", Counter(linked)-Counter(rust))]:
        for line in diff:
            op, args, value, bad = json.loads(line)
            print(sign, op, str(args)[:100], bytes(value)[:200], bad)
    raise ValueError("driver observations differ")
print(len(rust), "matching observations from five Rust and five linked driver fixtures", flush=True)
for name in required:
    if observe(name) == rust:
        raise ValueError("accepted bypass of " + name)
    print("Rejected bypass", name, flush=True)
import sys
sys.path.insert(0, str(Path("oracle").resolve()))
import integration
result = dict(signature=integration.signature(), observations=len(rust),
              observations_sha256=hashlib.sha256("\n".join(rust).encode()).hexdigest(),
              harness_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
              rejected_bypasses=required)
(work / "pipeline.json").write_text(json.dumps(result, indent=2) + "\n")
