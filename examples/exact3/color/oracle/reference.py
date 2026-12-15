"""Project the pin's release profile and three lock entries into scratch."""
import os
from pathlib import Path
import shutil

root = Path(os.environ["LANE_ROOT"])
rust = root / "rust"
dst = root / "scratch/reference"
dst.mkdir(exist_ok=True)
for crate in ["color", "num"]:
    shutil.copytree(rust / crate, dst / crate, dirs_exist_ok=True)
manifest = (rust / "Cargo.toml").read_text()
parts = ['[workspace]\nmembers = ["color", "num"]\nresolver = "2"']
for section in ["[workspace.package]", "[profile.release]"]:
    parts.append(section + manifest.split(section)[1].split("\n\n")[0])
(dst / "Cargo.toml").write_text("\n\n".join(parts) + "\n")
lock = (rust / "Cargo.lock").read_text().split("[[package]]")
keep = [p for p in lock[1:] if p.splitlines()[1] in {
    'name = "exact-color"', 'name = "exact-num"', 'name = "libm"'}]
assert len(keep) == 3
(dst / "Cargo.lock").write_text("[[package]]".join([lock[0], *keep]).rstrip() + "\n")
