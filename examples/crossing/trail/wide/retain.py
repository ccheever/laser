"""Vary just Gale's double cancellation without editing the frozen control."""
# @ref LLP 0049.017.011#carrying-state-through-blocks
from pathlib import Path

text = (Path(__file__).resolve().parents[1]/"rust/gale.rs").read_text()
body = text[text.index("const MAX:"):text.index("#[inline(always)]\nfn fare_inner")]
old = "*base.add(used)=q2;"
if body.count(old) != 1:
    raise ValueError("expected exactly one coalesced cancellation")
print(body.replace(old, "base.add(used).write_volatile(q0);base.add(used).write_volatile(q2);"))
