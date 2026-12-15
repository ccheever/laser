"""Bypass the fields group's Rust bodies with the K port. The unit test
module of scene_delta_properties.rs and everything after the adapted items
are kept byte for byte."""
from pathlib import Path
import shutil
here = Path(__file__).parent
src = Path("workspace/engine/core/src")
shutil.copyfile(here/"columns.rs", src/"scene_delta_columns.rs")
shutil.copyfile(here/"styles.rs", src/"scene_delta_styles.rs")
p = src/"scene_delta_properties.rs"
original = p.read_text()
tail = original[original.index("/// The resolved typography of one text row"):]
p.write_text((here/"properties.rs").read_text()+tail)
