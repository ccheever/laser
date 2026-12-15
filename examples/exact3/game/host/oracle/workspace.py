"""Make a private workspace with the original package and profile settings."""
from pathlib import Path
import json
import os
import shutil
import sys

tree = Path(os.environ["RUST_TREE"])
ref = tree / "game"
root = Path(os.environ["GH_WORK"]) / sys.argv[1]
for member in ("host", "mount"):
    shutil.copytree(ref / member, root / member)
shutil.copyfile(tree / "rust-toolchain.toml", root / "rust-toolchain.toml")
manifest = (ref / "Cargo.toml").read_text()
package = manifest[manifest.index("[workspace.package]"):manifest.index("[workspace.dependencies]")]
profiles = manifest[manifest.index("[profile.dev]"):]
gpu = json.dumps(str(tree / "gpu/device"))
(root / "Cargo.toml").write_text(
    '[workspace]\nmembers=["host","mount"]\nresolver="2"\n' + package +
    '[workspace.dependencies]\nexact-gpu-device={path=' + gpu + '}\n\n' + profiles)
lock = (ref / "Cargo.lock").read_text().split("[[package]]")
members = {'name = "exact-game-host"', 'name = "exact-game-mount"', 'name = "exact-gpu-device"'}
(root / "Cargo.lock").write_text("[[package]]".join(
    [lock[0]] + [p for p in lock[1:] if p.strip().splitlines()[0] in members]))
