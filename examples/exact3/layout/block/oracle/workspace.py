"""Project the pinned dependency closure into an isolated Cargo workspace."""
import json
import os
from pathlib import Path
import shutil
import sys

root = Path(os.environ["LANE_ROOT"])
src = root / "rust"
dst = Path(os.environ["TMPDIR"]) / sys.argv[1]
assert sys.argv[1] in ("reference", "integrated")
members = ["layout/" + name for name in "api block columns flex grid shapes unit".split()]
members.extend(["text/engine", "text/tables", "text/balance"])
dst.mkdir(exist_ok=True)
for name in members:
    shutil.copytree(src / name, dst / name, dirs_exist_ok=True)
for name in ["tools/browser/cargo.rs", "engine/cost/src/counter.rs", "engine/cost/src/resident.rs"]:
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
packages = {(src / name / "Cargo.toml").read_text().split('"')[1] for name in members}
packages.update("libm libc serde_json serde_core serde serde_derive itoa memchr zmij proc-macro2 quote unicode-ident".split())
versions = {"syn": "3.0.10", "hashbrown": "0.17.2", "foldhash": "0.2.0"}
parts = (src / "Cargo.lock").read_text().split("[[package]]")
keep = [parts[0]]
for part in parts[1:]:
    name, version = part.split('"')[1:4:2]
    if name not in packages and versions.get(name) != version:
        continue
    if name == "serde_json":
        part = part.replace(' "foldhash 0.2.0",\n', '').replace(' "indexmap",\n', '')
    if name == "serde":
        part = part.replace(' "serde_derive",\n', '')
    if name == "hashbrown":
        part = part.replace(' "allocator-api2",\n', '')
    for dep, ver in versions.items():
        part = part.replace(f'"{dep} {ver}"', f'"{dep}"')
    keep.append(part)
(dst / "Cargo.lock").write_text("[[package]]".join(keep))
