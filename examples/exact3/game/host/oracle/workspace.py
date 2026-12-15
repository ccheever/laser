"""Make a private two-member workspace using the exact pinned manifests and tests."""
from pathlib import Path
import os, shutil, sys
lane=Path(os.environ["LANE_ROOT"])
ref=lane/"rust/game"
root=lane/"scratch"/sys.argv[1]
for member in ("host","mount"):
    shutil.copytree(ref/member,root/member,dirs_exist_ok=True)
manifest=(ref/"Cargo.toml").read_text()
package=manifest[manifest.index("[workspace.package]"):manifest.index("[workspace.dependencies]")]
(root/"Cargo.toml").write_text('[workspace]\nmembers=["host","mount"]\nresolver="2"\n'+package+
    '[workspace.dependencies]\nexact-gpu-device={path="'+str(lane/"rust/gpu/device")+'"}\n')
lock=(ref/"Cargo.lock").read_text().split("[[package]]")
(root/"Cargo.lock").write_text("[[package]]".join([lock[0]]+[p for p in lock[1:] if p.strip().splitlines()[0] in
    ('name = "exact-game-host"','name = "exact-game-mount"','name = "exact-gpu-device"')]))
