# Core layout lane report

**Partial. Keep shipping Rust.** Five source files have complete K
implementations at rung 2. Twelve still depend on Rust for part of
their behavior. The unchanged crate tests block rung 3.

* Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f
* Laser 9d7587d8ff26367b49c573e7b913cfbdd79e2d64, rustc 1.100.1
* Eight dependency snapshots refreshed at 49a000de2, base snapshot 006
* Lane engine-core-layout. Local commits only. The lane rules
  exclude reviewers, remote commands and publishing.

## Coverage

| Highest rung | Files | Scope |
|---|---:|---|
| 0 | 32 | Rust tests still missing complete input replay |
| 1 | 0 | No verification-only claims |
| 2 | 18 | 5 complete sources, 12 partial sources, 1 replayed Rust test |
| 3 | 0 | Mixed driver runs with the unchanged crate failures |
| 4 | 0 | Coordinator only |

The ledger covers 50 files and 27,053 Rust lines. The five complete
files total 620 Rust lines. The 12 partial files total 8,435. Both
sparse table fixtures have replay, including the 200-cell case.
Hardware-dependent cost and final solved geometry still involve Rust.
The partial modal row now includes interior selection, saturated field
insets and scroll padding. Its 140 new Rust cases exercise the default
build. The native-only field branch has direct K guards.

| Completed file | New K ownership |
|---|---|
| templates.rs | Driver admission, immutable sorted directory, lookup and dynamic resolution |
| leaf/select.rs | Caption stream, selected value fallback, refresh requests and width cache |
| leaf/reservation.rs | Slot and generation radix index, change detection, snapshot decisions, effects and stale-key errors |
| undo.rs | All nine variants, indexed metadata holds, chunk transfer, settlement and retirement order |
| text_edit.rs | Short and long edits, summary and retirement requests, comparison and compaction cursors |

The adapter supplies allocation loans, typed records, identity and
session effects. The mixed driver still requires the Rust job. The
local implementation has 1,287 K lines and 44 exports. README.md lists
the public surface, boundaries and scaffolding counts.

## Results

The full `./check.sh` run wrote evidence.json and exited 1 at integration.
The production and replay hashes were checked against the actual joins.
The eight dependency snapshots were refreshed while the suite ran.
Both joins remained byte-identical. The dependency diagnostics in the
receipt come from the later `./check.sh bench` rerun of repro/check.py
on the refreshed 111-file join.

* Lean certified 408 of 826 sites on each target. The other 418
  sites per target retain runtime checks.
* All 895 vectors and 29 guards passed under native O3, ASan/UBSan,
  Pilot and Wasm. The 883 native rows came from unmodified Rust
  on macOS arm64. Twelve additional rows exercise x86-64 signed-zero
  ties. This lane did not run a Linux check.
* The substituted recorder matched every native row and rejected
  38 early returns. Changing successful answers changed recorded rows for
  16 entries and caused checked failures for 22. An adapter that discarded label
  output and rebuilt it in Rust failed the check.
* Ten text and reservation entries each passed a million generated
  comparisons. Five validators also checked 716,928 malformed strings.
  One million index operations agreed with BTreeMap. All 4,096
  generated groups matched the Rust table layout.
* All 250 targeted mutations failed replay. The separate kmutate sweep
  rejected 629 of 652 changes in 18 implementation files with no
  timeouts. It rejected 239 of 240 in the six implementation files
  for the five complete rows. The ledger accounts for 23 equivalent
  changes plus the separately checked F11. All 89 F11 tests passed.
* The select-enabled adapter library compiled. The unchanged Cargo
  tests ran with their default configuration.
* The layout dependency join accepts 11 typed probes. The missing
  synchronous flush call and the deliberate undeclared-call control
  both produced LSR0102. All four groups of npm run check passed,
  including 22 caps tests.

[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) links the independent findings
to their fixes and checks. The second audit verified the five source rows
with evidence gaps. Its verdict applies to the reviewed revision. Only the coordinator awards rung 4.

| Unchanged Rust tests through the mixed driver | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-core-layout | 146 | 3 | 34 |
| exact-core-cost | 35 | 0 | 17 |
| exact-core-plan | 457 | 1 | 0 |
| exact-core-http | 6 | 1 | 0 |

Each package has a same-host control in oracle/stock.json. All four packages match the mixed driver in
target counts, passes, failures, ignores and failing test names.

The three layout failures also occur on stock Rust. A growth check
expects a call at style.rs line 800 that appears at 864. An allocation
check counts two 65,544-byte allocations against an expected three.
The public call census omits LayoutJob::txn_set_text_style.
The plan census and HTTP extra_linear_row_work also fail on stock.
An earlier stock core-link product_grid build failed on the missing
clipboard field. BLOCKERS.md preserves the outputs. No pinned test or
reference file was edited.

## Remaining work

BLOCKERS.md links each partial source to a reduced K probe and gives
its outstanding fraction. The 49a000de2 dependency refresh includes
transaction and retirement helpers, accepted fragment and state access,
and calculation interning. The 11 job call signatures now check. A live
session still has to supply the calculation table, transactional tree,
journal, fragment owners, revalidation effects and release queue.
The mixed driver keeps the Rust job and solver state. The core session
also lacks synchronous flush delegation in K. The other 32 test files
lack complete input replay. A corrected upstream test pin and the
remaining driver integration are required for rung 3.

## Performance

The 17-pair template baseline took 15.52 ns in Rust and 38.20 ns through
K including conversion. Another 153 pairs compare nine stock and mixed
workloads. The 8,192-caption insertion, lookup and rollback workload
improved by a median 21.2% and used 1,264 KiB more peak process memory.
At 128 captions the mixed driver regressed 32.7%. Grid text remains
unresolved. Scroll interiors took 2.5 ns stock and 8.9 ns mixed.
The integrated mount-plus-rollback turn took 1,306.2 ns stock and
1,527.8 ns mixed, a paired median regression of 19.9% with the middle
half from 8.3% to 36.6%. See research.md for paired spreads, controls
and memory. Rust remains in place.
