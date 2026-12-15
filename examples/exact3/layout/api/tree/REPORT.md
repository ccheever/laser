# Layout API tree

The tree group covers nine assigned Rust files and 4,851 lines. The
whole group remains below rung 3. See coverage.csv for each row and
BLOCKERS.md for the compiler probes and the shared ownership boundary.

| Highest rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 1 | 0 | 0 | |
| 2 | 4 | 3,001 | style.rs, style/state.rs, style/undo.rs and all 12 cases in style/tests.rs |
| 3 | 5 | 1,850 | job_tree.rs, style/admission.rs, style/children.rs, style/order.rs and style/tree.rs |
| 4 | 0 | 0 | |

Rung 2 includes 2,465 partial implementation lines and 536 replayed
test lines. No test case was rewritten in the integrated Rust suites.

## Remaining work

* style.rs has a K tree, heap, field writers, immutable payloads, text
  versions and style comparison. The Rust test interface still lends
  its own slots, children and Rc references and performs high-level
  writes. One shared session must own those values across job yields.
* style/undo.rs has K snapshots, charged rollback, removal, slot reuse
  and retirement. The K journal tests restore an interrupted scan.
  Stock Rust transactions still retain and replay their own payloads.
  The job, transaction and leaf adapters need to use the same tree
  owner for edits, restores and releases.
* style/state.rs emits the field sequence, labels and numeric values
  through a K cursor. Rust supplies nested Debug text and Rc addresses.
  The independent K dump uses stable handles and packed fields.

## Verification

The standalone native64 and wasm32 Lean runs each approved 2,600 of
4,342 sites with 1,742 residual. The combined 12-group build at
9a723f226 approved 6,668 of 11,637 on each target with 4,969 residual.
Both release builds passed on each target. The order and refusal traces
matched the Rust oracle for eight sizes through 65,536 on each target.

The three K execution modes passed 149 checks, including 135 generated
from Rust answers. A second suite passed seven checks, including four
from txn and one repeated tree trace. That gives 155 distinct checks.

The full gate passed with compiler 2f0700f0 and Rust 1.100.1 after
the previous run stopped at a compiler checksum mismatch. The stock
release suites passed all 112 exact-layout and 67 exact-layout-flex
tests, including release linkage. Zero tests failed or were ignored.
The adapter emits warnings for unused helpers, imports and temporary
budget values. See evidence.json for the commands and compiler digest.

All 23 hand-seeded mutations were rejected. A separate kmutate run
refused one sampled fault per production file, 15 in all, with no
timeouts. Seven initial survivors led to new checks. This sample
does not exhaust the possible faults. See oracle/audit.tsv and
research.md for the cases and prior failures, including the compiler
change during the previous gate.

The repository check passed all 22 budget tests, issue validation
and the reference check.

## Baseline

Nine paired samples of 2,000 calls over 16,386 borrowed bytes gave a
median of 22.39 ms in Rust and 17.89 ms in K. The second Rust control
varied from 18.8 to 35.1 ms. The Rust entry also pays for dynamic tree
reads. No speed conclusion follows. Neither scan allocates per call by
inspection. The K tree uses a 24-word header, 56 u64 words per slot,
213 per shared style and 27 per text style before heap headers.
The heap reuses whole blocks and can fragment. See oracle/samples.csv
for the raw pairs and research.md for the allocation model.
