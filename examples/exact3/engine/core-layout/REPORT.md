# Core layout lane report

**Partial. Keep shipping Rust.** Five source files have complete K
implementations at rung 2. Twelve still depend on Rust for part of
their behavior. The unchanged crate tests block rung 3.

* Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f
* Laser 378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe, rustc 1.100.1
* Eight dependency snapshots refreshed at ff3c572c6, base text 003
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

| Completed file | New K ownership |
|---|---|
| templates.rs | Driver admission, immutable sorted directory, lookup and dynamic resolution |
| leaf/select.rs | Caption stream, selected value fallback, refresh requests and width cache |
| leaf/reservation.rs | Versioned UTF-8 map, snapshot, effects and stale-key errors |
| undo.rs | All nine variants, indexed metadata holds, chunk transfer, settlement and retirement order |
| text_edit.rs | Short and long edits, summary and retirement requests, comparison and compaction cursors |

The adapter supplies allocation loans, typed records, identity and
session effects. The mixed driver still requires the Rust job. The
local implementation has 963 K lines and 37 exports. README.md lists
the public surface, boundaries and scaffolding counts.

## Results

The full `./check.sh` run wrote evidence.json and exited 1 at integration.
The production and replay hashes were checked against the actual joins.

* Lean certified 291 of 567 sites on each target. The other 276 sites
  per target retain runtime checks.
* All 686 reference vectors and 16 guards passed under native O3,
  ASan/UBSan, Pilot and WebAssembly. The compiler rejects the negative
  undeclared-call check with LSR0102.
* All 220 targeted edits failed replay. The separate kmutate pass
  rejected 345 of 362 across all 17 implementation files, including
  197 of 200 for the five complete files. The 17 equivalent changes
  are recorded in mutation-survivors.tsv. No timeouts.
* The select-enabled adapter library compiled. The default Rust
  tests were run with their original configuration.
* npm run check passed all four groups including 22 caps tests.
  The 12 separate dependency probes produced the recorded errors.

| Unchanged Rust tests through the mixed driver | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-core-layout | 146 | 3 | 34 |
| exact-core-cost | 35 | 0 | 17 |
| exact-core-plan | 457 | 1 | 0 |
| exact-core-http | 6 | 1 | 0 |

The separate pinned stock run exited 101. Its command and results are
in oracle/stock.json. All four packages match the mixed driver in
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
its outstanding fraction. The missing job operations cover calculation
interning, revalidation, paragraph and shared style changes, accepted
fragment lookup, job serialization, transactional reparenting and
removal, measured leaf replacement and job retirement. The core session also
lacks synchronous flush delegation in K. These are
implementation gaps. The probes exercise proposed dependency calls
and do not establish a language limitation. A consistent upstream
test pin and the outstanding session work are both needed for rung 3.

The 17-pair template baseline took 18.57 ns in Rust and 43.26 ns
through K, including conversion. An additional 85 pairs compare five
stock and mixed-driver paths. Undo, reservation and select regressed.
The middle halves for grid text and rollback straddle zero. The
mount-plus-rollback turn took 1,351.8 ns stock and 1,437.9 ns mixed.
research.md includes the paired spread, control runs, memory costs
and limits. No result supports replacing the Rust subsystem.
