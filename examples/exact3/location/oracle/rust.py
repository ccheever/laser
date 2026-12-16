"""Link the exact release artifacts Cargo selected, even with an existing target cache."""
import json
import os
from pathlib import Path
import subprocess
import sys

root = Path(os.environ["RUST_TREE"])
s = Path(os.environ["S"])
name = sys.argv[1]
artifacts = subprocess.check_output(
    # fuzz_model unwinds to count Rust panics; release builds serde to abort.
    ["cargo", "build", "--offline", "--locked", *([] if name == "fuzz_model" else ["--release"]), "-p", "exact-location",
     "--message-format=json"], cwd=root, text=True)
libs = {}
for line in artifacts.splitlines():
    msg = json.loads(line)
    if msg["reason"] == "compiler-artifact":
        for path in msg["filenames"]:
            if path.endswith((".rlib", ".so", ".dylib")):
                libs[msg["target"]["name"]] = Path(path)
# fuzz_model unwinds so that it can count the inputs on which Rust panics.
args = ["rustc", *([] if name == "fuzz_model" else ["-C", "panic=abort", "-C", "lto=thin"]), "--edition=2021", "-O",
        "--extern", f"exact_location={libs['exact_location']}", "-o", s/name]
for directory in sorted({p.parent for p in libs.values()}):
    args.extend(["-L", f"dependency={directory}"])
if name == "fuzz_model":
    # The crate root is the unmodified source, built with debug assertions so
    # the development measurements exist. Only `forbid(unsafe_code)` is
    # dropped: the generated K binding calls C.
    src = root/"location/src"
    for module in ["codec", "model", "declared", "entity", "url", "restore", "redirect", "projection"]:
        link = s/(module+".rs")
        link.unlink(missing_ok=True)
        link.symlink_to(src/link.name)
    lib = (src/"lib.rs").read_text().split("#[cfg(test)]")[0]
    assert "#![forbid(unsafe_code)]\n" in lib
    oracle = Path(__file__).resolve().parent
    (s/"fuzz_model.rs").write_text(lib.replace("#![forbid(unsafe_code)]\n", "") +
        'mod k {\n    include!(env!("LOC_BINDINGS"));\n}\n' +
        f'include!("{oracle/"fuzz_model.rs"}");\n')
    os.environ["LOC_ORACLE"] = str(oracle)
    args.extend([s/"fuzz_model.rs", "-C", "debug-assertions=yes", "--extern", f"serde={libs['serde']}",
                 "-C", f"link-arg={s/'location.o'}"])
elif name == "harvest":
    args.extend([s/"harvest.rs", "-C", "debug-assertions=yes", "--extern", f"serde={libs['serde']}"])
else:
    args.extend([Path(__file__).resolve().with_name(name+".rs"), "-C", f"link-arg={s/'location.o'}"])
    if name == "bench":
        args.extend(["--extern", f"serde={libs['serde']}"])
subprocess.run(args, cwd=root, check=True)
