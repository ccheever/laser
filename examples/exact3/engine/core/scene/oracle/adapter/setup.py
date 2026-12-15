"""Bypass the scene group's directories, pending delta decisions and
publication state with the K port: scene_delta.rs and scene_delta_host.rs
are replaced by the adapter's, adapted from the originals. The adapter's
scene_delta.rs keeps the projections and the pending delta; two child
modules hold the K page table and directory (scene_delta_radix.rs) and a
revision's encoding (scene_delta_wire.rs). Nothing else changes."""
from pathlib import Path
import shutil
here = Path(__file__).parent
src = Path("workspace/engine/core/src")
for name in ["scene_delta.rs", "scene_delta_radix.rs", "scene_delta_wire.rs", "scene_delta_host.rs"]:
    shutil.copyfile(here / name, src / name)
