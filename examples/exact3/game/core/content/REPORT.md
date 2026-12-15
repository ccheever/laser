# Game core Content on compiler 335a4d45

## What moved

The live session now lends capacity and typed game roots to a K array.
K owns queue order, the active window, free root selection, restore lookup
and the transfer of each due row. This replaces the Rust VecDeque and
temporary restore map. K also writes the complete text of eleven Content
refusals. Rust still constructs the game's typed Fragment.

The authoring path moved eligibility traversal, error text and resource
classification to K. LookPart keeps its packed input and K directory.
K advances the cursor that asks for each game decoder. Presentation now
routes all three scope modes through K and lends only the selected static
row's bytes. A release Wasm game calls those scopes through the adapter.

One row changed status. In game/core/tests/content.rs the game without
content used to reopen a checkpoint entirely through Rust. The detached
adapter now uses History's K decisions to restore input and sequence
publication. The unchanged test passes with the provider and fails with
`restore stopped before publication` when its K call is skipped.
Three additional stock checkpoint vectors exercise History's open, load
and commit path. This makes the test file replayed at rung 3. Typed
checkpoint roots stay with the host. No source was raised to complete.

## Coverage by highest evidence

| Rung | Files | Rust newlines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 9 | 3,711 |
| 4 | 0 | 0 |

| Status | Files | Rust newlines |
|---|---:|---:|
| Complete source | 1 | 148 |
| Partial source | 4 | 1,753 |
| Replayed tests | 4 | 1,810 |

The assignment counts 3,720 lines including terminal empty lines.
The rung covers only the named behavior in coverage.csv. The complete
source is authoring/command_value.rs. The four partial sources still
contain these mixed ranges, each counted in full.

* **authoring.rs** needs open Listing reflection and derived metadata
  to construct typed descriptions. This affects 289 of 659 lines.
* **content.rs** needs stored game-specific makers, retained typed
  resources and deferred publication. This affects 403 of 670 lines.
* **look_read.rs** needs the game's typed Data and Clone operations,
  dependency recorder and scope error bridge. This affects 21 of 112 lines.
* **look_rows.rs** needs heterogeneous typed storage and codec lifetimes
  for retained Rc values. This affects 53 of 312 lines.

See BLOCKERS.md for the exact ranges and the four K probes. The line
counts measure affected source. They include decisions K already owns.

## Verification

The full pre-edit check passed at b6a8643bd7 before implementation.
It approved 2,388 of 4,366 sites on each target, passed 463 cases and
caught 134 targeted mutations. The final clean archive used da4d28eb0e
with fresh build and cache directories, compiler 335a4d45 and rustc
1.100.1 on Linux x86-64. No macOS host was available.

* The join used 84 source entries plus three declarations extracted
  from History. Lean approved 2,481 of 4,493 sites on native64 and
  wasm32. Each target retained 2,012 checks.
* The five million generated comparisons matched the stock library.
  The endpoint matrix agreed on all 6,272 cases including 1,036
  acceptances. It checks raw command bits, status and text with both
  zero signs, infinities, NaNs and subnormals. The additional comparisons
  covered 45,056 refusal messages and short buffers, 100,000 session
  steps and 16,384 decimal writes.
* Seed 19 on the five new or edited files caught 78 of 80 sampled
  changes with zero timeouts. Both equivalent changes give a nonzero
  kmutate status. See mutation-survivors.tsv. Unchanged command_value,
  content and display retain their final samples on 9d7587d8 in
  oracle/sample-review.tsv, with 23 of 24 changes caught.
* The independent build without RUST_TREE reproduced the joined source
  and the 296,968-byte Wasm module byte for byte. The release game
  matched stock Rust in all three presentation scopes. A separate
  release bake probe checked three requests and the eight-byte layout.
  The K Wasm harness checked 108 normal and 68 delivery calls.
* All 439 reference rows matched. Optimized native, ASan/UBSan and Pilot
  agreed on 483 cases and three further History replays. The check caught
  167 targeted mutations and five separate guard deletions. The four
  isolated guard cases passed. All 24 skipped-call controls were detected.
* The adapted core passed 887 tests with 19 ignored. Scene passed 127
  with two ignored. All 27 selected Scene Text tests passed. Every
  assigned test had an observed K call, with 19 in Content, 27 in
  initializers, four in bake and five in rows. History supplies the
  checkpoint call. The other 54 have Content calls. All four original
  Rust test files were identical to the pinned sources. Cargo reached
  52 Content and two History bindings. The separate reference harness
  reached one additional numeric classification binding.
* The offline repository gate passed 22 budget tests, issue formatting
  and LLP validation. The compiler and Lean checker hashes stayed
  unchanged. The clean archive hash matched before and after the run.
* `python3 ../oracle/ledger.py --groups --newlines` accepted all 166
  assignments including the nine Content rows. It lists receipts
  independently and allows earlier compiler pins for other groups.

## Aggregate check

At integration b6a8643bd7 the lead's `../check.sh build` stopped after
joining 202 sources. The standalone probe in `../oracle/imports.py`
emits GcProgress without declaring its GcStatus sum. The output included

```text
RuntimeError: GcProgress failed to check for another reason
fields.lsrk: [LSR0101] Error line 2:2 (24..40): unknown type `GcStatus`
fields.lsrk: [LSR0203] Error line 1:1 (0..22): public record GcProgress needs a nonempty Copy layout with fixed-width numbers, bool or public record fields
```

The same generated joined.lsrk passed separate Lean verification and
release builds on both targets. Each approved 6,908 of 12,535 checks,
leaving 5,627. Wasm used 820,450 bytes. The original aggregate command
still fails. Only the lead may change that probe. NOTES.md records the
request. The standalone Content check includes its own complete gates.

## Benchmark

Nine paired samples of 20,000 Content hashes gave medians of 6.303 ms
in Rust and 7.494 ms in K. Each checksum was 9530260944857441600.
The combined benchmark process peaked at 10,752 KiB RSS. This measures
hashing only on a shared host. See oracle/benchmark-update6.txt.

## Process history

The existing independent review and its reproductions remain in
AUDIT-RESPONSE.md. The new release game and checkpoint checks supersede
the earlier open integration questions. The first standalone boundary
link reported E0463. Using dependency paths from Cargo resolved it.
The first K digest writer hit LSR0105. The corrected u32 shift produced
the expected ABI. Other recovered failures are recorded in research.md.

An early npm run in a previous pass triggered an automatic npm version
GET to registry.npmjs.org/npm, contrary to the lane's network restriction.
Subsequent npm checks used offline mode with the notifier disabled.
No compiler edits, installs or pushes were made.
