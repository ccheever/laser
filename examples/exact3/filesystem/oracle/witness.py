"""Require a completed K call for every API operation and both CLI entries."""
import os
from pathlib import Path

seen = set(Path(os.environ["FS_WITNESS"]).read_bytes())
missing = set(range(1, 27)) - seen
if missing:
    raise SystemExit(f"missing K entries {sorted(missing)}")
print(len(seen), "K entries observed")
