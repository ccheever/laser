"""Compare the native request driver with the original Rust archive builder.

Called after a fresh harvest. The only fake processes are local recorders.
The unchanged observation functions are compiled a second time, with the
three world modules replaced by the same adapter used by Cargo.
"""
import json
import os
from pathlib import Path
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

def observe():
    out = subprocess.check_output(["./reference", "subject::harvest", "--nocapture",
                                   "--test-threads=1"], cwd=work, text=True, env=env)
    if "4 passed; 0 failed" not in out:
        raise ValueError(out[-600:])
    return sorted(s.split("VECTOR", 1)[1] for s in out.splitlines() if "VECTOR" in s)

rust = observe()
src = work / "apple/tool/src/build"
adapter = Path("oracle/adapter")
for item in ("world_audit.rs", "bridge.rs"):
    shutil.copyfile(adapter / item, src / item)
shutil.copyfile(work / "abi/world.rs", src / "bindings.rs")
# The original private test-only observer requests the individual headers.
# The normal driver gets those same fragments via at_world_attach.
extra = """
fn contact_header() -> &'static str {
    static TEXT: std::sync::LazyLock<String> = std::sync::LazyLock::new(||
        k::as_text(k::bytes(|d| k::at_world_header(2,d)).unwrap()));
    &TEXT
}
fn session_bridge_header() -> &'static str {
    static TEXT: std::sync::LazyLock<String> = std::sync::LazyLock::new(||
        k::as_text(k::bytes(|d| k::at_world_header(1,d)).unwrap()));
    &TEXT
}
"""
(src / "world.rs").write_text((adapter / "world.rs").read_text() +
                              (adapter / "archive.rs").read_text() + extra +
                              Path("oracle/observe.rs").read_text())
cmd = ["rustc", "-L", "native=.", "-l", "static=world", "--edition=2021",
       "-O", "--test", "reference.rs"]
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
print(len(rust), "matching observations from four Rust and four linked driver fixtures")
