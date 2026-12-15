"""Instrument only the scratch binding. Record actual completed native calls."""
from pathlib import Path
import re

base = Path("integrated/game/core/src")
binding = Path("combined/combined.rs").read_text()
sources = "".join((base/p).read_text() for p in ("around.rs", "sim/presentation.rs", "view.rs"))
names = sorted(set(re.findall(r"crate::kv::(gc_\w+)\(", sources)))
# The Tree provider now calls the propagation planner inside its K
# cursor. Observe both native entry points used for each world tick.
tree = (base / "hier.rs").read_text()
for entry in ("gc_tree_tick", "gc_tree_report"):
    assert f"k::{entry}(" in tree, entry
    names.append(entry)
assert 0 < len(names) < 64
for index, name in enumerate(names):
    match = re.search(rf"^    let st = unsafe \{{ laser_{name}\(.*$", binding, re.M)
    assert match, name
    # Return the initialized result without entering the archive, one
    # entry at a time. Never count that early return as a completed call.
    binding = binding[:match.start()] + f"""
    if crate::kv::bypass({index}) {{return Ok(out_ret);}}
{match[0]}
    if st==0 {{crate::kv::observed({index});}}
""" + binding[match.end():]
Path("tracked.rs").write_text(binding)
Path("entry-names").write_text("\n".join(names)+"\n")
