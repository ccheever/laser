# Core layout lane report

**Partial. Keep shipping Rust.** Five source files have complete K
implementations at rung 2. Twelve still depend on Rust for part of
their behavior. The unchanged crate tests block rung 3.

* Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f
* Laser 3214567e49a7c269f30b969994aa3e2fde1541a2, rustc 1.100.1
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

## Update 7

K now owns sparse reservation page selection, chunked equality,
wide caption output, table part classification and parent context
decisions. The map partitions a 64-bit key into a 36-bit page address
and 28 remaining bits. A full page fits the u32 binding. The wide
label path uses 4,096-byte windows and one lookahead byte. Tests use
maximum keys and short windows crossing UTF-8 boundaries. No billion-key
map or 4 GiB string was allocated. The table row stays partial because
Rust still traverses the live tree and installs solver children.

The independent audit found three weaknesses in the checks. The
bridge accepted a Rust select width after calling K. A corrupt radix
path with a repeated branch bit survived. The clean check reused old
mutation counts. All three have executable regression checks now.
See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for reproductions, fixes
and the smaller findings.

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
local implementation has 1,652 K lines, 51 ordinary exports and two owner methods. README.md lists
the public surface, boundaries and scaffolding counts.

## Results

The full gate compares package outcomes with stock by failing name,
target count, passes, failures, ignored count and exit status. The
select-enabled build must succeed. Stock failures still block rung 3.

* Lean certified 481 of 946 sites on each target. The other 465 retain
  runtime checks. The pre-edit join on this compiler had 472 of 927.
* All 966 replay cases passed on native O3, ASan/UBSan, Pilot and Wasm.
  There are 895 committed vectors and 71 guard and ownership tests.
  Of the vectors, 883 came from stock Rust on macOS arm64. Twelve
  exercise the x86-64 signed-zero convention. An optimized Rust min and max probe
  agreed with 24 native inversion cases. This lane ran on macOS only.
* The traced recorder matched 883 native rows and 20,574 additional
  words. All 47 skipped calls and all 47 separately linked stock
  answer controls were rejected. In 57 post-success challenges the
  recorder exited normally. Thirty-four changed only recorded rows,
  17 changed only private observations and six changed both. A scratch adapter using Rust's
  width formula after the K call failed the revised bridge check.
* Thirteen text, reservation and page operations were exercised on
  a million generated inputs each. Five validators checked 716,928
  malformed strings. A million index operations agreed with BTreeMap.
  One million line operations and one million intrinsic size operations
  matched Rust. The comparison preserves exact stored size bits,
  including signed zero, infinity, NaN and subnormals.
* The table checks cover 4,096 generated section orders and 4,096
  sparse span groups. The new context replay covers nine kinds, eight
  display flag combinations and five parent states.
* All 262 targeted mutations failed replay. Fresh kmutate runs on
  all 22 implementation files rejected 769 of 793 sampled changes on
  Update 7. All 24 survivors have equivalence arguments. The completed
  per-file inputs and pins are in oracle/sweeps.json. The final gate
  verified two local logs and ran 20 files after the scheduler
  restart. The 262 targeted results were also local to this run.
  No committed receipt can skip a clean run.
* The 111-file layout join accepts 11 typed calls. The still-missing
  synchronous flush and the deliberate unknown-call control both
  produced LSR0102. The inline capture ran all 12 original tests.
  The test-scope check covered 32 files, including its two loan tests.
* Repository checks passed separately, including 22 caps tests and
  2,371 references across 337 LLP documents. The combined check
  exceeded its 60-second budget on five attempts.

| Unchanged Rust tests through the mixed driver | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-core-layout | 146 | 3 | 34 |
| exact-core-cost | 35 | 0 | 17 |
| exact-core-plan | 457 | 1 | 0 |
| exact-core-http | 6 | 1 | 0 |

The first Update 6 comparison was discarded because Cargo reused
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

There were 17 alternating release pairs on each of 13 workloads.
All 204 driver pairs matched checksums across stock Rust, the mixed
driver and a second stock run. The 17 same-process template pairs
took a median 18.50 ns per call in Rust and 43.17 ns through K.
The template sample overlapped an earlier integration check on the
shared host. The driver comparisons ran after the mutation sweep.

Each change below is the paired mixed time relative to stock. The
middle half describes the spread across pairs. RSS is median process
high water in KiB.

| Workload | Paired median | Middle half | Stock RSS | Mixed RSS |
|---|---:|---:|---:|---:|
| Sections and rollback | +7.4% | −4.2% to +20.0% | 3,632 | 3,696 |
| 32 image sizes per turn | +4.5% | +2.5% to +6.8% | 3,232 | 3,216 |
| Settled line operations | +6.7% | +2.0% to +12.8% | 2,944 | 2,880 |
| Undo across three chunks | +447.4% | +394.8% to +481.4% | 2,736 | 2,704 |
| Integrated text mount and rollback | +19.6% | +12.6% to +48.1% | 3,184 | 3,248 |
| 8,192 reservations per turn | −17.6% | −27.8% to −14.5% | 21,696 | 22,944 |

The largest reservation batch used 1,248 KiB more peak RSS. The
128-entry batch took 48.4% longer. The speedup on larger batches
does not establish parity across primary workloads. Keep shipping
Rust. [research.md](research.md) gives all 221 pairs in summary,
including controls, memory costs and the next profiling experiment.
