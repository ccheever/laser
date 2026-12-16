# plan-kernel-helpers

## Coverage

All seven source files have integrated rung 3 evidence. Five complete
files (activation, design, head, lib, uses) account for 1,712 lines.
Two partial files (bridge, decorations) account for 1,364. The total is
3,076 lines. No file stops at rung 1 or 2, none is at rung 4, and there
are no separate Rust test files.

## Verification

The full check passed on Linux x86-64 with K 335a4d45 (update 6, merged
from port/exact3) and rustc 1.100.1 (20ddd0171 2026-11-25). Lean
approved 3,890 of 6,730 sites, leaving 2,840 run-time checks. The 1,101
Rust comparisons and 22 private checks passed on optimized native,
ASan/UBSan, Pilot and Wasm: 1,123 cases on each. All 230 rows of
oracle/mutations.tsv were refused. `./check.sh k-only`, with no Rust
tree, repeated those 1,123 cases on all four and the 230 refusals.

The unchanged helper and apple-stamp suites passed 9 and 21 tests. The
linked adapter matched all 1,101 Rust comparisons. All 64 skipped K
calls caused differences or panics. The seeded native comparison
matched on 27,000,000 cases across 27 entry points. The pinned Rust
Debug table matched the committed 1,825 escape transitions. The audit's
supplemental corpus passed 8 cases on each build and refused its 6
faults.

In the scaling test (head_of over a chain of N views, decode over N
spans), K grew by 7.97x and 8.40x from N=1,000 to 8,000; Rust grew by
10.01x and 7.83x in the same run. Earlier runs on the same compiler gave
K 4.73x and 5.95x on a quiet host and 7.52x and 12.72x under load. The
limit is 16x; quadratic growth would be 64x.

kmutate ran on all 23 implementation files, and again on the five
files changed after their first sweep: 532 faults, 460 refused, 6 timed
out, 66 accepted. Each accepted fault is now a refused row of
oracle/mutations.tsv (51), an equivalence line in
mutation-survivors.tsv (14), or a hang (debug.lsrk 22).

## Scope of the two partial files

K controls the ordering of decoration setter requests and errors, map
diagnostics and the paint cursor across scoped colour requests. The
shared kernel-style port lacks the runtime that writes a typed
StyleProps patch and owns its scoped colour handles. Rust still supplies
the setter and diagnostics, scoped bindings, extended colour interning
and handle storage. The affected function spans cover at most 41/327
lines of decorations.rs and 365/1,037 of bridge.rs. Both reduced K
cases under repro/ passed. Nondefault Motion colour links remain
unverified, and the vendored Motion colour math is the colour lane's
own libm reduction (audit finding 4). See BLOCKERS.md.

Compiler update 6 adds shared records, edited arguments across files
and borrowed arenas, which is what the typed patch and handle storage
needed. Moving that storage into K is the next step for both files.

## Baseline

Nine paired trials of 10,000 mixed grant calls on 335a4d45 gave medians
of 5.674 ms for Rust and 18.375 ms for K. The per-trial K/Rust ratio
ran from 2.51 to 4.11, median 3.03. The Rust allocator recorded
1,860,000 bytes for Rust and zero for K, excluding stack and native
storage. The shared host's load average was about 82.
