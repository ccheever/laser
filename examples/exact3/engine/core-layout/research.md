# Core layout port study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Verification
**Author:** Codex
**Date:** 2026-12-15

## Plan

Compare 100,000 resolutions of the two generated columns at 16 points per
round, 17 alternating pairs after warmup, plus a second Rust observation
each round. Include encoding, allocation, ABI and materialization of both
typed results. Report medians and paired quartiles. Keep Rust unless
every primary workload shows parity or better with uncertainty, including
the integrated driver. This small workload alone cannot justify adoption.

## Grid templates

[observed] At compiler dc92ac9b, 34 vectors and a refusal test passed all
three arms and wasm32. Seventeen edits failed. The recipe comes directly
from tests/generated/mod.rs. The oracle adds an access function to a
scratch copy of the private Rust module and leaves its implementation
intact. The K core makes two passes, validates before writing and needs no
heap. It owns the partition and breadth resolution, including the first
repeat's position and mode. Driver installation, lookup, allocation and
typed result materialization remain Rust. ABI words for authored percents
use the original basis points. Frozen layout/api tags are joined unchanged.

[observed] oracle/bench.csv gives 18.62 ns Rust and 42.98 ns K per call.
The paired median overhead was 130.94% with middle half 115.13–132.00%.
Rust against itself gave −2.92% with middle half −16.48–−1.93%.
The K adapter allocates another 40 bytes of input and 68 of output per
call beyond typed storage. These are payload sizes, excluding allocator
rounding and stack. Neither a driver workload nor allocation parity was
measured.

[inferred] Try retaining the encoded plan in the driver and borrowing
scratch before changing K. Joining shared.lsrk avoids duplicating tags.
Native record imports cannot represent its nested and floating fields or
serve the Wasm build. No new language change proposed. The lane forbids
reviewers, so Astra, Fable and Neon seats remain open.

## Sparse table formation

[observed] K walks a linked list of downward spans per row group and
writes placements without expanding column spans. The first overflow
mutation survived when the overflowing cell came last. A third cell
exposed the incorrect x on the next placement. The 201-row regression
uses 601 input, 401 output and 201 scratch u32s, 4,812 bytes excluding
typed DOM and result rows. A link per input cell replaces the Rust
vector of sorted, merged active runs. Expired links are retired when
the cursor reaches them. A row cannot block itself.

[inferred] Tall groups with many equal expiries could favor Rust's
coalescing. The two-column benchmark measures a different operation.
No table speed claim. The grid cap of 4096 is a local stand-in for
layout/grid placement, absent from the snapshot. Rust owns DOM traversal,
group ordering, solver jobs, allocation and style application. No new
syntax proposal. The first adapter replaces only group placement, line
conversion and template resolution. All Rust tests remain intact.

## Terminal geometry and leaf policy

[observed] The oracle enumerates all 35 layout kinds. Dedicated vectors
exercise half ties in both directions, signed zero, subnormals, infinities,
NaN payloads, length saturation, per-side border painting, font-family
boundaries, reversed vertical travel and scroll overflow. Snap keeps
nonfinite payloads as integers. The terminal call borrows 120 bytes on
the stack, scroll conversion uses 92 bytes and the leaf and font decisions
take scalars. No K heap. The terminal ABI still borrows the Rust core's
resolution of the uniform border and the clone of unrelated style fields.
Layout kind classification and FontId packing stand in for missing
core/layout helpers. Measurer, shaper, solver and job ownership remain
in Rust. The shared templates workload gives no timing for these paths.

[inferred] Keep raw payloads at the boundary. Typed K records would still
need packing for these cross-language calls. No language change proposed.

## CSS font operations

[observed] K owns scalar font traversal including all 28 MathOp variants,
viewport fallback, clamp operand order, signed-zero selection, saturation,
undefined results and read flags. Each five-word input operation uses
four stack words at worst. The ABI needs another five header and three
result words. The Rust implementation borrows typed operations and uses
recursive frames. No integrated speed or peak stack comparison is available.
K rejects a cycle once the descent exceeds the operation count. A requested
result with no definition is distinct from insufficient workspace.

[observed] Removing the checked u16 range end survived when an invalid
index subsequently produced the same missing result. A direct 65535/65536
end check now distinguishes these conditions. The general length evaluator,
calculation interning, mutable environments and dynamic resolver remain Rust.

[inferred] The explicit evaluation stack avoids recursion and preserves
the order of observable reads. Keep it pending evidence for a verified
recursive operation. No new language change proposed.
