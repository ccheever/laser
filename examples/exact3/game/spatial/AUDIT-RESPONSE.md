# Independent audit response for spatial

## F1. Slab ties and the sign of zero

The reviewer used a box from (−1, −1, −1) to (1, 1, 1), origin and
direction (1, 0, 0) and maximum distance −0. The new regression first
failed on all three arms with code 1, leaving 22 of 23 cases passing.
The x86-64 case expected +0 and got −0. The native arm64 result for the
same maximum is −0.

The adapter now tells `game_space_host_clip` the compilation target.
K selects the right operand on tied exits for x86-64 and Wasm and
preserves the negative zero for arm64. `test_space_slab_signed_zero`
exercises both policies on any host. The original Rust comparison in
`oracle/geometry.rs` includes the reported input, tied faces and the
original 100,000 generated cases. The comparison keeps the zero sign and
treats NaNs by class. Linux x86-64 remains a cross-host confirmation.

## F6. Math comparison

The joined math source is the game/math turn implementation with its
original types and license. `oracle/turn.sh` verifies libm 0.2.16 and
links the Cargo-reported artifact. The seeded driver checks both signs,
subnormals, reduction thresholds, infinities and NaNs along with one
million generated bit patterns. The log distinguishes libm mismatches
from platform deviations for each function. The existing square-root
comparison runs separately.

## F7. Persistent overlap graph

K stores cell size and coarse threshold, hashes every occupied fine
cell, keeps oversized envelopes on a coarse chain, and recycles removed
memberships. A row that spans multiple cells contributes once at the
lowest common cell. K orders hits by identity before handing them to
the callback. A coarse request or a span larger than the directory and
all rows combined uses a scan. A query can span 65,535 by 65,537 cells
without overflowing the loop that visits coarse entries.

Adjacency growth now releases the old segment into a size-class list.
K simulates all grants before changing either end of an edge. Short
loans request the required capacity and leave the published graph
intact. The adapter lends vectors, retries capacity requests, translates
panic statuses and calls the visitor. Portable slice lengths fit u32.

The persistent replay compares the stock update, query, removal and
neighbor trace. The loan checks cover exact credit, retries, generation
replacement and overflow. The reuse check establishes that a local miss
examines no distant rows, a coarse row remains visible, a freed segment
is reused without extending the edge buffer, and a two-cell hit appears
once. The full-width test covers the largest u32 cell count. The
integrated graph driver compares the actual capture file byte for byte.

## F8. Dependency snapshots

The game/data text, digest and type sources are from the tree recorded
in `vendor/data/snapshot`. The shared text and number definitions are
from base snapshot 006. The build selects only the needed declarations
from committed K. Standalone builds have no dependency on a Rust tree or
a sibling port. The example, digest, script and boundary checks all use
these sources.

## Additional controls

* R9. Every generated binding in the scratch adapter can return early
  when `PORT_SKIP_K` is set. The graph control must fail its runtime
  test and report the skipped initialization call. An unrelated build
  failure cannot satisfy this check.
* R10. No adapter uses a serialization derive. Rust still owns ECS
  access, revision history and reverse spots, out-of-grid ordinal
  fallback, query callbacks, timing and console output. The coverage
  table records the limits of the live index and query ports.
* R11. The generator tests one million byte strings each for UTF-8,
  text search and the public reading formatter. It includes invalid
  encodings, partial scalars, empty patterns, missing cells, control
  characters, full and short destinations and extreme binary64 values.
  Valid formatted lines use the unchanged Rust fixture and formatter.
  K's internal decimal reader accepts the grammar of that fixed fixture.
* R12. Logged counts distinguish stock tests, secondary drivers, duplicate
  controls, ignored tests and generated refusals. Mutation samples and
  the permanent controls are reported separately. The portable batch
  reports numeric errors. Full engine fault messages and the public
  delivery lifecycle remain partial.

## Final verification

The clean archive at `c0d97dae4` passed both the full and Rust-free
builds on Darwin arm64. SHA-256 manifests of the source directory agreed
before and after. The run passed 682 three-arm cases, 227 Wasm checks
and 201 integration tests, with two upstream steering tests ignored.
All 52 deliberate mutations were rejected. The separate seed 2 results,
including the targeted replays and two equivalent edits, are in
[research.md](research.md) and [the ledger](mutation-survivors.tsv).

The geometry driver reported zero sign differences. Both trigonometric
functions matched libm for 1,000,014 inputs each. The platform library
differed 59 times for sine and 105 times for cosine by at most one ULP.
All 400,000 square roots matched both references.

Of 38 files, eight are complete and eight replayed at rung 3. The 22
partial rows include two with integrated subsets, thirteen at rung 2
and seven at rung 1. The [coverage table](coverage.csv) describes the
remaining host work and evidence needed per file.
