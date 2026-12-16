"""Bypass the keyed group's receipt admission, reconciliation diff, move
target, mount order, intervals and region forest with the K port: keyed.rs,
keyed/replace.rs and keyed/schedule.rs are replaced by the adapter's (the
first two generated from the originals with asserted replacements).
Nothing else changes."""
from pathlib import Path
import shutil
here = Path(__file__).parent
src = Path("workspace/engine/core/src")
for name in ["keyed.rs", "keyed/replace.rs", "keyed/schedule.rs"]:
    shutil.copyfile(here / name, src / name)
