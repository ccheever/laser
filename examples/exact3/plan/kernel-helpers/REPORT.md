# plan-kernel-helpers

## Coverage

All seven source files have integrated rung 3 evidence. Five complete
files (activation, design, head, lib, uses) account for 1,712 lines.
Two partial files (bridge, decorations) account for 1,364. The total is
3,076 lines. No file stops at rung 1 or 2, none is at rung 4, and there
are no separate Rust test files.

## Verification

The full check passed on Linux x86-64 with K 3214567e (update 7, merged
from port/exact3) and rustc 1.100.1 (20ddd0171 2026-11-25), with no
change to the K. Lean approved 3,894 of 6,730 sites (3,890 on
335a4d45), leaving 2,836 run-time checks. The 1,101
Rust comparisons and 22 private checks passed on optimized native,
ASan/UBSan, Pilot and Wasm: 1,123 cases on each. All 230 rows of
oracle/mutations.tsv were refused. `./check.sh k-only`, with no Rust
tree, repeated those 1,123 cases on all four and the 230 refusals from
a `git archive` copy, on 335a4d45 and on 3214567e. The suite runs now
pass `--native-timeout-ms 3600000`: the native suite took 172 s to
208 s on the loaded host, close to update 7's five-minute default.

The unchanged helper and apple-stamp suites passed 9 and 21 tests. The
linked adapter matched all 1,101 Rust comparisons. All 64 skipped K
calls caused differences or panics. The seeded native comparison
matched on 27,000,000 cases across 27 entry points. The pinned Rust
Debug table matched the committed 1,825 escape transitions. The audit's
supplemental corpus passed 8 cases on each build and refused its 6
faults.

In the scaling test (head_of over a chain of N views, decode over N
spans), K grew by 8.00x and 8.07x from N=1,000 to 8,000; Rust grew by
7.45x and 8.22x in the same run. Runs on 335a4d45 gave K between 4.73x
and 12.72x depending on load. The limit is 16x; quadratic growth would
be 64x.

kmutate ran on all 23 implementation files, and again on the five
files changed after their first sweep: 532 faults, 460 refused, 6 timed
out, 66 accepted. Each accepted fault is now a refused row of
oracle/mutations.tsv (51), an equivalence line in
mutation-survivors.tsv (14), or a hang (debug.lsrk 22). No K file,
vector or test changed under update 7, so the sweep stands with the
pins it ran under (91ed8193 and 335a4d45; see README).

## Scope of the two partial files

Both are stopped by one capability: the exact-kernel-style runtime in
K. Every kernel file the adapter still calls is partial in the
kernel/style lane at this merge: generated.rs (StyleProps::set_dynamic,
clear, written), theme.rs and metrics.rs, wide.rs and profiled.rs,
roles.rs and gradient.rs (color_text). This crate may only vendor that
code unchanged, and declaring the patch or the interners here would
fork kernel/style's types file. The function spans held back are at
most 365 of 1,037 lines of bridge.rs and 41 of 327 of decorations.rs.
Both reduced K cases under repro/ passed. This is a dependency, not a
compiler limit: updates 6 and 7 give that lane what moving the patch
into K needs. Nondefault Motion colour links remain unverified, and the
vendored Motion colour math is the colour lane's own libm reduction
(audit finding 4). See BLOCKERS.md.

## Baseline

Nine paired trials of 10,000 mixed grant calls on 3214567e gave medians
of 11.778 ms for Rust and 43.122 ms for K. The per-trial K/Rust ratio
ran from 1.30 to 5.10, median 2.95, at a load average near 250. On
335a4d45 at a load near 82 the medians were 5.674 ms and 18.375 ms,
ratio 3.03. The Rust allocator recorded 1,860,000 bytes for Rust and
zero for K, excluding stack and native storage.
