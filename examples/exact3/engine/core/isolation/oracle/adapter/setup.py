"""Bypass the sub-arena table's accounting, quarantine batches, slot
positions and poison table with the K port: sub_arena.rs keeps its public
items and unit tests, and its table and turn are impl.rs. Nothing else
changes."""
from pathlib import Path
here = Path(__file__).parent
path = Path("workspace/engine/core/src/sub_arena.rs")
text = path.read_text()
start = text.index("#[derive(Clone, Debug, PartialEq, Eq)]\nstruct SlotUsage {")
end = text.index("#[cfg(test)]\nmod tests {")
text = text[:start] + (here / "impl.rs").read_text() + "\n" + text[end:]
head = "//! (`LLP 1210.000` D1–D2, `LLP 1222.000` D1). Adds zero bytes to `CoreSession` when unused (`P9`).\n"
assert text.count(head) == 1
text = text.replace(head, head + "//! Adapter: the accounting, batches, slot positions and poison table are K's\n"
                    "//! (isolation/arena.lsrk, poison.lsrk).\n")
path.write_text(text)
