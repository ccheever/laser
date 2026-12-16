# Core layout lane report

**Partial. Keep shipping Rust.** Five source files have complete K
implementations at rung 2. Twelve still depend on Rust for part of
their behavior. The unchanged crate tests block rung 3.

* Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f
* Laser 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039, rustc 1.100.1
* Eight dependency snapshots refreshed at 49a000de2, base files match 007
* Lane engine-core-layout. Local commits only. The lane rules
  exclude reviewers, remote commands and publishing.

## Coverage

| Highest rung | Files | Scope |
|---|---:|---|
| 0 | 31 | Rust tests awaiting replay |
| 1 | 0 | No verification-only claims |
| 2 | 19 | 5 complete sources, 12 partial sources, 1 partial test and 1 replayed test |
| 3 | 0 | Mixed driver runs with the unchanged crate failures |
| 4 | 0 | Coordinator only |

The ledger covers 50 files and 27,053 Rust lines. The five complete
files total 620 Rust lines. The 12 partial sources total 8,435. Both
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

## What moved on Update 6

The one coverage increase is `src/inline_tests.rs`, from untouched
to partial at rung 2. All 12 original tests now supply K inputs, with
312 routing choices and 202 settled line operations. The captures do
not reproduce the full shaped glyphs, EXGL bytes or solver output.
Each source below stays partial.

| Rust file | Moved to K | Remaining Rust work |
|---|---|---|
| inline.rs | Hyphen routing, live line IDs, lazy snapshot and rollback | Shaping, EXGL and synthetic run children |
| leaf.rs | Size validation and stored bits, stale or absent node handling, refresh choice | TextSource measurements and installation in LayoutJob |
| lib.rs | Intrinsic map lifetime and turn settlement | Live job and other driver records |
| table.rs | Caption and section order, anonymous row runs and first header and footer precedence | DOM traversal, style and solver installation |
| flush.rs | Symbol size lookup | Polling, deduplication and publication |
| state.rs | Ordered intrinsic inspection and snapshot status | Diagnostic formatting and accepted job state |

The adapter supplies allocation loans, typed records, identity and
session effects. The mixed driver still requires the Rust job. The
local implementation has 1,568 K lines, 46 ordinary exports and two owner methods. README.md lists
the public surface, boundaries and scaffolding counts.

## Results

The full `./check.sh` run wrote evidence.json and exited 1 at integration.
The production and replay hashes were checked against the actual joins.
The layout probes use the 111-file dependency join. The reference
workspace and the original Rust expectations were unchanged.

* Lean certified 468 of 927 sites per target. Each retains 459 runtime
  checks. Before the edits this compiler certified 410 of 826.
* Native O3, ASan/UBSan, Pilot and Wasm passed 959 tests each. That
  includes 895 vectors, 29 prior guards and 35 new tests. Of the vectors,
  883 came from stock Rust on macOS arm64. Twelve exercise the x86-64
  signed-zero convention. There was no Linux run.
* The mixed recorder matched all 883 native rows and rejected skipped
  calls and changed results at all 42 entries. Altered answers changed
  the recorded rows at 16 entries and triggered checked failures at 26.
* Ten text and reservation entries each passed a million generated
  comparisons. Five validators also checked 716,928 malformed strings.
  One million index operations agreed with BTreeMap. One million line
  operations and one million intrinsic size operations matched Rust.
  Both size dimensions include both signs of zero, both infinities,
  NaN and subnormals. Comparisons use exact stored bits.
* The table comparisons cover 4,096 generated section orders and
  4,096 generated sparse span groups.
* All 250 targeted mutations failed replay. The file sweeps now cover
  22 implementations. They rejected 770 of 793 changes. The 18 unchanged
  files retain the 9d7587d8 receipts with 629 of 652 rejected and all
  23 survivors documented as equivalent. The four edited implementations
  rejected 141 of 141 on 335a4d45 after retries. F11 remains separate.
  Its 89 tests passed. See oracle/sweeps.json for each file's pin and digest.
* The select-enabled adapter library compiled. The unchanged Cargo
  tests ran with their default configuration.
* The layout dependency join accepts 11 typed probes. The missing
  synchronous flush call and the deliberate undeclared-call control
  both produced LSR0102. All four repository checks passed individually,
  including 22 caps tests and 2,233 references across 328 LLP documents.
  The combined `npm run check` passed in 32.94 seconds on the final
  retry after three 60-second timeouts.

[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) links the independent findings
to their fixes and checks. The second audit verified the five source rows
with evidence gaps. Its verdict applies to the reviewed revision. Only the coordinator awards rung 4.

| Unchanged Rust tests through the mixed driver | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-core-layout | 146 | 3 | 34 |
| exact-core-cost | 35 | 0 | 17 |
| exact-core-plan | 457 | 1 | 0 |
| exact-core-http | 6 | 1 | 0 |

The first post-edit comparison was discarded because Cargo reused
an inline capture artifact for the stock driver. The harness now gives
package tests their own target directory and rejects capture markers.
The first line-map sweep also had nine timeouts. The pre-edit mixed
cost case missed one instruction bound on the first run and passed
three targeted retries and a complete cost rerun. BLOCKERS.md retains
all three incidents.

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

The release runs contain 17 alternating pairs per workload, 221 pairs
in total. Stock and mixed driver checksums matched in all 204 process
pairs. Template resolution in the same process took 18.03 ns in Rust
and 41.80 ns through K. The table shows paired percentage changes
relative to stock and median peak process memory in KiB.

| Workload | Paired median | Middle half | Stock RSS | Mixed RSS |
|---|---:|---:|---:|---:|
| Sections and rollback | +20.7% | −6.3% to +30.5% | 3,664 | 3,744 |
| 32 image sizes per turn | +26.0% | +4.2% to +45.0% | 3,232 | 3,280 |
| Settled line operations | −5.5% | −24.6% to +15.1% | 2,976 | 2,880 |
| Integrated text mount and rollback | +13.7% | −1.9% to +48.0% | 3,168 | 3,248 |

The 8,192-entry reservation batch improved by 27.5% at the median
and used 1,056 KiB more peak RSS. The second Rust control also ran
13.2% faster on that workload. Size updates and undo regressed, and
the spread on lines, sections and rollback leaves parity unresolved.
See [research.md](research.md) for every comparison, the control
runs, memory costs and the scope of the remaining work. The port
does not qualify for adoption.
