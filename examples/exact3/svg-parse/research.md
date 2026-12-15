# SVG parsing study

First slice, hex and packing. The optional packed value needs bit 32 for
transparent black. The original fixture and short form tests passed on
all three arms, 7/8 Lean sites approved. Replacing 17 by 16 failed all
three. The oracle needs the Exact3 toolchain and panic strategy. Initial
rustc 1.93.1 failed E0514, then 1.100.1 reported "requires panic strategy
abort" until the driver used -Cpanic=abort. K uses scalar locals, no heap.
The host supplies test inputs and compares values. The baseline below
will measure complete calls after correctness checks.

Schema. The K generator emits 24,153 bytes and uses an 8 KiB bitset
per table. Wasm and native generation agree on all constants and role
order. This reader targets the pinned schema, assumes well-formed JSON
outside selected fields and unescaped ASCII identifiers. It does not
replace serde_json for arbitrary documents. Node handles filesystem and
Wasm buffers. Dynamic eq_at silently accepted the wrong key (see lane
BLOCKERS.md). A K byte loop fixed it. No compiler edits or Rust fallback.
