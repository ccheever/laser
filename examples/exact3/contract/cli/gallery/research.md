# Gallery and preview port study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Compiler, Verification
**Author:** Codex
**Date:** 2026-12-15

## Interface and baseline

[observed] The [assignment](../PLAN.md#dependency-order) puts the
driver before this group. Its ledger currently supplies no running
compiler. The active evidence gates are in [PORTING](../../../PORTING.md#proving-a-port).
Use u32 offsets in portable loans per LLP 0041.004, separate u64 totals
and explicit publication. The [measurement plan](README.md#measurement-plan)
covers one eager owned result. The allocator counters include Rust
packing, growth and copies. They count cumulative requested bytes,
not peak RSS. K uses caller loans without heap allocation in cells.

[observed] The lane excludes independent reviewers, agents and remote
commands. Astra 6.3, Fable and Neon seats remain open. This is an author
assessment only. Keep shipping Rust until integrated parity is resolved.

## Cells

[observed] The shipped Rust function and the adapter returned the same
ordered pairs on [30 inputs](oracle/cells.tsv). A duplicate name varies
every occurrence, even when the defaults differ. A repeated value still
produces a row. An empty input produces one empty row. A one-word short
loan is rejected before publication. A malformed row fails separately.

[observed] In [11 alternating pairs](oracle/bench.txt) of 2,000 owned
results, median adapter time was 37.61% above optimized Rust. The second
and tenth ordered differences were +24.04% and +57.02%, a descriptive
range on this shared machine. The repeat control ranged from -23.71%
to +14.87%. Rust requested 1,389 bytes and K with transport requested
1,955 bytes, both in 43 allocation calls. These timings include allocator
instrumentation and exclude loading and compiling an app.

[inferred] The adapter interns strings, grows a word loan and reconstructs
owned Rust strings. A caller already using IDs should be measured separately
during integration. The explicit cursor makes the size check visible,
though Lean retains checks on the second traversal. No syntax change
is justified by this example. Keep Rust.

The first sweep failed with `audit_cells`. It rejected 38/40 edits.
Changing the overflow guard to >= or deleting it survived. Factoring
the extent check lets a replay distinguish the last representable word
and the next without allocating a 16 GiB destination.
