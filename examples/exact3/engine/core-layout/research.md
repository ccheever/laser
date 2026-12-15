# Core layout port study

**Type:** Research
**Status:** Partial, blocked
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

## Incremental text

[observed] K compares up to 4,096 bytes per poll, floors the copy end
to a character boundary, validates non-ASCII with base snapshot 003,
and owns the sorted (line length, count) histogram, collapsed word
spacing and 128-entry compact cursor. Inputs include a Japanese CRLF
boundary, the 512-row caption, 175 distinct line lengths, nonbreaking
space, equal repeated text and edits on both sides of byte 4,096.
The adapter retains pointer and call identity guards, short-string fast
path, allocation, Rust String and Rc publication, grid measurement and
retirement. A new copy takes 24 cursor bytes, a 4 KiB transfer buffer and,
for n bytes of grid input, eight bytes per possible distinct length
including zero. At 1 MiB the histogram loan is 11,592 bytes, before final
typed pairs. Rust grows a BTreeMap. Sorted insertion can be quadratic in
the number of distinct lengths. No measurement establishes parity.

[observed] An initial UTF-8 mutant deleted invalid-byte handling. It
stalled on the same invalid byte. Both native test processes were
stopped. The retained mutant changes the error class instead. A failed
loan and invalid UTF-8 must leave the cursor and destination unchanged
before retry. The scratch test suite also compares every copied byte.

[inferred] A checked cursor and direct block loan work across yields.
Keep host strings until a shared K session can retain them. Do not add
syntax for a borrowed view that could survive the loan.

## Turn progress and publication

[observed] With no credit, a nonempty undo log remains pending. A unit
releases up to 32 records and spent saturates. The oracle opens a real
turn and isolates this portion after the job finishes. A separate trace
pushes 131 records and pops through empty. Three words are sufficient
for either the drain or cursor. The Rust adapter still allocates the
payload chunks and owns their drops. Logical sizes beyond u32 are
refused by the K cursor. The adapter assumes ordinary representable
job sizes. It cannot serve as a general 64-bit storage replacement.

[observed] Native, sanitizer, Pilot and Wasm agree on promotion through
150 children. Replay uses the original orphan operation and declarations
from the vendored tree. A 64-slot window fits on the Wasm stack and
the trace checks the cleared parent fields. Rust additionally checks
ordered roots and rollback. Neither the K test nor the quota function
owns the job journal. Root packing costs four words. Delta normalization
uses six. Commit and rollback share the drain calculation and differ in
how the adapter disposes of the returned prefix.

[observed] Style probes cover all 35 kinds before optional button
configuration, both position cases and invalid overflow. The flush
probe supplies duplicate leaf notifications, negative and excessive
baselines, and withdrawal. Only the frame normalization moved to K.
The keyboard probes vary the owner's gap and expansion policy. The
reservation probes exercise stale and absent keys, unchanged strings,
caption handling and ordinary leaves. Conditional select width uses
the actual measured widest option. The standalone guard covers linked
popup action. No end-to-end linked select build is claimed.

[inferred] The next meaningful interface is a job that can be resumed,
retired or rolled back under the same accounting contract. Keep the
host's typed holds until that boundary exists. Per-field ABI calls
may cost more than the predicates they replace. A single persistent
session would let the study measure repeated access without packing
each field. No syntax change is proposed for these decisions.

## Evidence and limits

[observed] The production join builds without the Rust workspace. Lean
approved 219 of 395 sites on each target. The remaining 176 keep runtime
checks. The final replay passed 402 reference vectors and eight guard
tests on each native arm and Wasm. All 144 targeted edits failed in
the three-arm run. Adding the exact compaction guard and replacing
the tree stand-in raised the replay from 409 to 410 checks. The final
receipt combines that expanded replay with the mutation runs and the
four package runs against the same library. The expanded harness
was checked in stages. It has not been rerun from an empty cache as
one command.

[observed] The separate kmutate pass sampled 12 changes per implementation
file, or fewer if exhausted, with all 31 for the driver credit calculation.
It refused 204 of 222. The 18 survivors and their equivalences are in
mutation-survivors.tsv. Exact-size results, the 65-record drain on two
credits, non-point style payloads and exactly 128 histogram bins all
needed stronger checks. The ASCII fast path could be deleted without
changing results because base_scalar also handles ASCII. The pass measures
observable correctness and cannot establish that this optimization survives.

[observed] The adapter and stock runs agree on the failing test names in
core-layout, core-plan and core-http. The entire core-cost package passed
through the adapter, including measured column edits. The two sparse-grid
cases pass through the runtime adapter and their span data is replayed
against the private Rust formation method. The overlap assertions on
final coordinates and the high-span time bound still involve Rust solvers.
The other fixture families lack exhaustive K replay. No ownership,
timing or adoption claim follows from the mixed run.

[observed] The e1c90be60 refresh replaced the test-only local orphan
step. The join uses frozen layout/api declarations and budget code,
and base snapshot 003 text validation, unchanged in 004. Remaining local
encodings include core layout kind tags, font identifiers, style words,
grid tracks, cursor words and scalar calculation tags. Their owners
are listed in the README. The other vendored sources are snapshots,
not proof of linked K implementations. The dependency ledgers still
lack the job and layout session. The lane disallows reviewers and
remote commands, so no review or rung 4 is claimed.
