"""Relink the same integrated Rust client with one K source fault at a time."""
from pathlib import Path
import os
import subprocess
import sys

source = Path("api.lsrk").read_text()
link = Path(__file__).resolve().parents[1] / "link.py"
folder = Path("mutant").resolve()
folder.mkdir(exist_ok=True)
for name, old, new in [
    ("empty_origin", "for i in 8..<text.len:", "for i in 9..<text.len:"),
    ("tier_edge", "medium: f32=0.7", "medium: f32=0.71"),
    ("only_loss_can_use_last_slot", "if tag==2: limit=", "if tag>=2: limit="),
    ("old_envelope_refuses_focus", "if src[0]>=128 and length", "if length"),
    ("whole_forces_same_fields", "r.has_fields=false", "r.has_fields=true"),
    ("near_plane_is_visible", "depth>=0.0", "depth>0.0"),
    ("infinite_inset", "gh_finite(v:) and v>=0.0", "v>=0.0"),
    ("two_pixel_floor", "surface.width>=2", "surface.width>=3"),
    ("stopped_run_keeps_release", "q[row+j]=q[old+j]", "q[row+j]=q[old+j]\n\t\tq[row+9]=0"),
]:
    assert source.count(old) == 1, old
    (folder / "api.lsrk").write_text(source.replace(old, new))
    subprocess.run([os.environ["LASER"], "build", "api.lsrk", "--release", "--lean",
                    "--target=native64", "--static-lib", "libapi.a"], cwd=folder,
                   stdout=subprocess.DEVNULL, check=True)
    subprocess.run([sys.executable, link, "integrated-mutant"], check=True,
                   env=dict(os.environ, GH_ARCHIVE=str(folder)))
    result = subprocess.run(["./integrated-mutant", "--exact", name], text=True,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    assert result.returncode == 101 and f"test {name} ... FAILED" in result.stdout, result.stdout
    print("refused integrated", name)
