"""Project only the required members and their pinned lock entries into scratch."""
import json
import os
from pathlib import Path
import re
import shutil
import sys

root = Path(os.environ["LANE_ROOT"])
rust = root / "rust"
adapter = sys.argv[1:] == ["integrated"]
dst = root / "scratch" / ("integrated" if adapter else "reference")
members = ["color", "num"] + (["motion"] if adapter else [])
dst.mkdir(exist_ok=True)
for crate in members:
    shutil.copytree(rust / crate, dst / crate, dirs_exist_ok=True)
manifest = (rust / "Cargo.toml").read_text()
parts = [f'[workspace]\nmembers = {json.dumps(members)}\nresolver = "2"']
for section in ["[workspace.package]", "[profile.release]"]:
    parts.append(section + manifest.split(section)[1].split("\n\n")[0])
(dst / "Cargo.toml").write_text("\n\n".join(parts) + "\n")
lock = (rust / "Cargo.lock").read_text().split("[[package]]")
names = {f'name = "exact-{m}"' for m in members} | {'name = "libm"'}
keep = [p for p in lock[1:] if p.splitlines()[1] in names]
assert len(keep) == len(names)
if adapter:
    # No Rust library dependencies in the replacement color crate.
    cargo = dst / "color/Cargo.toml"
    cargo.write_text(cargo.read_text().split("[dependencies]")[0])
    keep = [p.split("dependencies =")[0] + "\n" if p.startswith('\nname = "exact-color"') else p
            for p in keep]
    src = dst / "color/src"
    raw = (src/"lib.rs").read_text() + (src/"mix.rs").read_text()
    surface = []
    for name in ["Space","Wide","Parsed","Rgba8","MixSpace","HueMethod","Interpolation"]:
        decl = re.search(r'#\[derive[^\n]+\]\n(?:#\[allow\(missing_docs\)\]\n)?pub (?:struct|enum) '
                         + name + r' \{.*?\n\}', raw, re.S)[0]
        surface.append(decl)
        if "pub enum" in decl and name != "Parsed":
            values = re.findall(r"^    (\w+),$", decl, re.M)
            table = ", ".join(f"{name}::{v}" for v in values)
            surface.append(f"const {name.upper()}: [{name};{len(values)}] = [{table}];")
            if name == "MixSpace":
                tags = ", ".join(f"Space::{v} as u32" for v in values)
                surface.append(f"const TAGS: [u32;{len(values)}] = [{tags}];")
    (src/"surface.rs").write_text("\n".join(surface)+"\n")
    for path in ["mix.rs","named.rs"]:
        (src/path).unlink()
    shutil.copy("oracle/adapter/lib.rs",src/"lib.rs")
    shutil.copy(root/"scratch/native/color.rs",src/"color.rs")
(dst / "Cargo.lock").write_text("[[package]]".join([lock[0], *keep]).rstrip() + "\n")
