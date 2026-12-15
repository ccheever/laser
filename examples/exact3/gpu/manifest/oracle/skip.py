"""Make a temporary set of generated host bindings which skip every K call."""
import os, re
from pathlib import Path
s = Path(os.environ["S"])
actual = (s/"abi/gm.rs").read_text()
skipped, count = re.subn(r"(?m)^pub fn gm_.*? \{$", r"\g<0>\n    return Err(LaserError::OverflowTrap);", actual)
assert count and count == actual.count("pub fn gm_")
(s/"skipped.rs").write_text(skipped)
print(f"Disabled {count} K bindings for negative control")
