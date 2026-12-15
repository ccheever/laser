"""Project the pinned dependency closure into an isolated Cargo workspace."""
import json
import os
from pathlib import Path
import shutil
import sys

src = Path(os.environ["RUST_TREE"]).resolve()
dst = Path(os.environ["TMPDIR"]) / sys.argv[1]
assert sys.argv[1] in ("reference", "integrated", "recording", "parity")
members = ["layout/" + name for name in "api block columns flex grid shapes unit corpus".split()]
members.extend(["text/engine", "text/tables", "text/balance"])
if sys.argv[1]=="parity":
    members.extend("layout/parity kernel/style kernel/schema svg-parse num color motion".split())
    dest = dst / "kernel/tables/schema.json"
    dest.parent.mkdir(parents=True, exist_ok=True)
    shutil.copytree(src/"kernel/tables", dest.parent, dirs_exist_ok=True)
dst.mkdir(exist_ok=True)
for name in members:
    shutil.copytree(src / name, dst / name, dirs_exist_ok=True)
# copytree restores the pin's old mtimes. Invalidate Cargo artifacts left
# by prior probes, including tests appended to an otherwise stock crate.
for name in ("layout/api","layout/block"):
    (dst / name / "src/lib.rs").touch()
for name in ["layout/parity/tests/suite/effects.rs", "layout/parity/replaced-clamp-contexts.tsv",
             "tools/browser/cargo.rs", "engine/cost/src/counter.rs", "engine/cost/src/resident.rs"]:
    (dst / name).parent.mkdir(exist_ok=True, parents=True)
    shutil.copyfile(src / name, dst / name)

manifest = (src / "Cargo.toml").read_text()
package = manifest[manifest.index("[workspace.package]"):manifest.index("# ibex3")]
(dst / "Cargo.toml").write_text(
    "[workspace]\nmembers = " + json.dumps(members) + '\nresolver = "2"\n' + package
    + manifest[manifest.index("[profile.release]"):manifest.index("# The wasm")]
)
# Only the features selected by these manifests contribute dependencies.
# Remove version qualifiers where the workspace has just one version.
import re
packages = {re.search(r'^name = "([^"]+)"', (src/name/"Cargo.toml").read_text(), re.M)[1]
            for name in members}
packages.update("libm libc serde_json serde_core serde serde_derive itoa memchr zmij proc-macro2 quote unicode-ident".split())
versions = {"syn": "3.0.10", "hashbrown": "0.17.2", "foldhash": "0.2.0"}
packages.update("cfg-if generic-array typenum version_check".split())
versions.update({"sha2": "0.10.9", "block-buffer": "0.10.4", "crypto-common": "0.1.7",
                 "digest": "0.10.7", "cpufeatures": "0.2.17"})
if sys.argv[1]=="parity":
    packages.update("tempfile windows-link rustix linux-raw-sys bitflags errno once_cell fastrand smol_str borsh cfg_aliases bytes smallvec dtoa-short dtoa".split())
    versions.update({"getrandom":"0.4.4", "r-efi":"7.2.0", "windows-sys":"0.61.2", "cssparser":"0.37.0"})
parts = (src / "Cargo.lock").read_text().split("[[package]]")
keep = [parts[0]]
for part in parts[1:]:
    name, version = part.split('"')[1:4:2]
    if name not in packages and versions.get(name) != version:
        continue
    if name == "serde_json":
        part = part.replace(' "foldhash 0.2.0",\n', '').replace(' "indexmap",\n', '')
    if name == "smallvec":
        part = part.split("dependencies =")[0]+"\n"
    if name == "serde" and sys.argv[1]!="parity":
        part = part.replace(' "serde_derive",\n', '')
    if name == "digest":
        part = part.replace(' "subtle",\n', '')
    if name == "hashbrown":
        part = part.replace(' "allocator-api2",\n', '')
    for dep, ver in versions.items():
        part = part.replace(f'"{dep} {ver}"', f'"{dep}"')
    keep.append(part)
(dst / "Cargo.lock").write_text("[[package]]".join(keep))

if sys.argv[1] in ("integrated", "parity"):
    # Leave every test byte and its original threshold in place. Drop all
    # Rust index bodies. Observe successful crossings only in the test overlay.
    p = dst / "layout/block/src/bands.rs"
    rust = p.read_text()
    threshold = next(line for line in rust.splitlines() if line.startswith("const SMALL_LIMIT:"))
    tests = rust[rust.index("#[cfg(test)]"):]
    adapter = Path("oracle/adapter/bands.rs").read_text()
    for op in ("add", "next_bottom", "edges", "free"):
        pos = adapter.index("{", adapter.index("pub fn " + op + "(")) + 1
        adapter = adapter[:pos] + f'\n        eprintln!("lb-native {op}");' + adapter[pos:]
    p.write_text(adapter + "\n#[cfg(test)]\n" + threshold + "\n" + tests)
    assert p.read_text().endswith(tests)

if sys.argv[1] == "recording":
    p = dst / "layout/block/src/bands.rs"
    rust = p.read_text()
    offset = rust.index("#[cfg(test)]")
    body = rust[:offset].replace("struct Bands {", "struct StockBands {")
    body = body.replace("impl Bands {", "impl StockBands {")
    p.write_text(body + Path("oracle/trace.rs").read_text() + rust[offset:])

if sys.argv[1] in ("parity","integrated"):
    sys.path.insert(0,"geometry/oracle")
    from overlay import install
    install(dst, False)
    from metric_overlay import metrics
    metrics(dst, False)
    from trim_overlay import trim
    trim(dst, False)
    from value_overlay import values
    values(dst, False)
    from vertical_overlay import vertical
    vertical(dst, False)
    from frame_overlay import frame
    frame(dst, False)
    import csv,runpy
    with open("GROUPS.tsv") as assignments:
        for group in csv.DictReader(assignments,delimiter="\t"):
            overlay=Path(group["group"])/"oracle/overlay.py"
            if group["group"]!="geometry" and overlay.is_file():
                runpy.run_path(str(overlay))["install"](dst,False)
