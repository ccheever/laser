"""Bypass the scene group's directories, pending delta decisions and
publication state with the K port: scene_delta.rs and scene_delta_host.rs
are replaced by the adapter's (generated from the originals with asserted
replacements). Nothing else changes."""
from pathlib import Path
import shutil
here = Path(__file__).parent
src = Path("workspace/engine/core/src")
for name in ["scene_delta.rs", "scene_delta_host.rs"]:
    shutil.copyfile(here / name, src / name)
