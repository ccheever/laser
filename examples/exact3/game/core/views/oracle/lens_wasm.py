"""Compile Rust's actual Lens validator and the adapter under wasm target cfg."""
from pathlib import Path
import os
import subprocess

root = Path(os.environ["VIEWS"])
target = "wasm32-unknown-unknown"
lib = subprocess.check_output(["rustc","--target",target,"--print","target-libdir"],text=True)
if not list(Path(lib.strip()).glob("libstd-*.rlib")):
    print("not run: rustc wasm32-unknown-unknown standard library unavailable")
    raise SystemExit(0)

source = (Path(os.environ["RUST_TREE"])/"game/core/src/view.rs").read_text()
start = source.index("    pub fn validate(&self) {")
end = source.index("\n    }",start) + 6
original = source[start:end]
adapter = "    pub fn validate(&self) {\n"+(root/"oracle/adapter/lens.rs").read_text()+"    }"
template = (root/"oracle/lens_wasm.rs").read_text()
for name,body in (("original",original),("adapter",adapter)):
    path = Path(name+".rs")
    path.write_text(template.replace("// VALIDATOR",body))
    for mode in ("debug","release"):
        subprocess.run(["rustc","--edition=2021","--crate-type=cdylib","--target",target,
                        "-Cpanic=abort","-Copt-level=2","-Coverflow-checks=yes",
                        "-Cdebug-assertions="+("yes" if mode=="debug" else "no"),
                        str(path),"-o",name+"-"+mode+".wasm"],check=True)
subprocess.run(["node",root/"oracle/lens_wasm.mjs"],check=True)
