# Apple session integration report

**The joined build passes on system Python 3.9.6. Rung 3 is blocked.**
The fleet build produced Lean-checked native64 and wasm32 libraries
from the same K source. The unmodified Rust suite has failures on this
pin. Shipping Rust is unchanged.

## Fleet build

From the Apple directory run `./check.sh build` in the pinned compiler
environment. The check creates an output directory if one is absent.
It builds nine groups, force-loads 20 native archives and compiles the
joined K unit for each target. None of these builds ran Rust or tests.
The earlier fix landed. At 2eb275736a three provider files had moved
again. At 6af607bf61 the shared branch still had the same Apple tree.
The follow-up is on `lane/apple-lead`.

| Clean port/exact3 checkout | Seconds | Exit | ABI functions per target |
| --- | ---: | ---: | ---: |
| Unmodified 2eb275736a | 11.777 | 1 | No joined output |
| Local fast-forward to d30ebcf770, empty target and cache | 58.088 | 0 | 776 |
| Local fast-forward to 24158b084f, automatically created directories | 56.926 | 0 | 776 |
| Bundle applied locally to 6af607bf61 through 8e5f261f5b | 76.300 | 0 | 776 |

The unmodified build rejected plan/semantics/topology.lsrk in the lead,
scene/pixel_grid.lsrk in snapshot and num/text.lsrk in Canvas, then
refused the incomplete join. All three published copies match 31a620780c.
Three session files still match aa4e82d684. The [provider hashes](oracle/provider-pins.json)
were checked against those revisions. A one-byte change to each of the
six copies failed validation. The old Canvas list matches upstream again.

Each successful [build](build-evidence.json) used system Python 3.9.6
and recorded exactly 22 Lean release builds. The second ran with
LANE_ROOT, RUST_TREE, CARGO_TARGET_DIR and LASER_CACHE_DIR unset.
Each checkout stayed clean. Both targets expose every one of the 765
component ABI functions plus 11 provider exports. The runs produced
byte-identical K, native and Wasm outputs. Lean approved 12,044 sites
and left 8,920 runtime checks on each target. The compiler was 3214567e,
Exact3 was fa6a2bcc and the separate Rust comparison used rustc 1.100.1
on macOS arm64.

The original audit at 9103dc16d5 attempted to link 15 archives after
a snapshot provider rejection. The runner now clears stale outputs and
checks the independent group manifest before either final compile or
link. The manifest check rejected all 20 omissions, 20 duplicate entries
and 20 substitutions. [Research](research.md) records the earlier clean
clones, forced target failures, compiler experiments and timings.

## Coverage

[GROUPS.tsv](GROUPS.tsv) partitions all 47 files and 15,921 Rust lines
exactly once. The [lead ledger](coverage.csv) covers the five completed
sources and two replayed tests. The eight staffed directories retain
their own ledgers. The snapshot writer superseded the lead's earlier
implementation at the merge through 9103dc16d5.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 0 | 2 | 311 |
| 1 | 0 | 0 |
| 2 | 45 | 15,610 |
| 3 or 4 | 0 | 0 |

Ten complete sources account for 874 lines. Seven replayed tests
account for 1,689 lines. The 28 partial files include 13,047 lines,
including their unported portions. The two untouched files are the
product and native event tests. The latter post directly to the engine.
The gesture writer advanced gestures.rs to rung 2. The original typed
event borrow remains with the provider.

[SEAMS.tsv](SEAMS.tsv) lists 18 interfaces with a checked consumer and
16 published for adoption. All have [K implementations](EXPORTS.md)
across 17 modules. The [reverse index](shared/waiting.tsv) covers 26
waiting files with 11,974 lines. Interface counts overlap. Four more
paths depend on platform or source inspection work outside those modules.
[NEEDS.md](NEEDS.md) lists 32 requests by provider and affected path.
[LEAD-NOTES.md](LEAD-NOTES.md) records the group decisions. The original
33 records and 165 fields are unchanged.

## Comparisons

The lead matched 351 Rust observations and 47 diagnostic vectors.
The portable and admission suites passed 313 and 59 cases respectively
on native O3, ASan/UBSan, Pilot and Wasm. The persistent owner passed
298 assertions. One million wire plans included 33,227 accepted,
52,412 missing a seek and 914,361 refused. All 14 seeds and six decoder
challenges were detected. All 26 omitted calls and all 26 altered results
changed an observable outcome. The stock-matching restorations agreed.

The two default Cargo runs each exited 101. Session passed 73 tests
with two failures. The dependent exact-apple-origin passed all 29 tests.
[Lead evidence](evidence.json) preserves the target counts and diagnostics.
Snapshot passed 285 cases per backend. The check detected all 17 omitted
calls and all 17 altered results, and all 17 restored answers matched.
Its raw catalogue covered 18 tables, 5,796 tier queries and 126 membership
checks. The separate snapshot Cargo run recorded 77 session passes,
two failures and 29 dependent passes on each side.

The earlier nine-pair selector benchmark measured a median of 2.115917 ms
for K and 1.761417 ms for Rust per million calls. The registry used 40
bytes. A second paired run peaked at 5,619,712 bytes RSS. See
[research.md](research.md) for workloads and measurement limits.

### End-to-end run

The full `./check.sh` on system Python 3.9.6 took 26 minutes 48 seconds
and exited 0 with **matched stock failures**. This includes all group
checks and Cargo comparisons. The 20-minute limit applies to the
separate build-only command. The [combined evidence](combined-evidence.json)
records the lead and native failures. The gesture group independently
checked its stock diagnostics and returned 0. None of these comparisons
award rung 3.

All 20 archives passed the native smoke test. The joined K source and
both libraries matched the cold build byte for byte. The comparison
rejected seven altered reports covering missing targets, changed test
names, a changed image source location, an additional gesture failure,
a discarded snapshot publication and a discarded adapter result.

| Group | Cases per backend |
| --- | ---: |
| Lead | 372 |
| Snapshot | 285 |
| Gestures, including three lead cases | 224 |
| Text, including the bucket guard | 509 |
| Canvas | 557 |
| Calls | 155 |
| Window, including 65 controller cases | 282 |
| Session | 621 |
| Contracts | 126 |
| Group total | 3,131 |
| Record relays, shared modules and session providers | 62 |
| Total | 3,193 |

These counts are for each of native O3, ASan/UBSan, Pilot and Wasm.
The repeated join of the 22 shared cases adds no new cases. All 33
frozen records crossed module boundaries by value, edit and arena and
passed the native record-slice checks. Storage comparisons matched
6,561 turn histories, 25 intent pairs and 132 wake lifetimes.

The joint native run passed 50 focused cases on each side. Omitting
either side of the visitor handoff failed the intended session test.
The two revision catalogues matched 1,224 checks, 66 core loans
and 68 image loans. The [gesture samples](gestures/evidence.json)
accounted for all 176 faults with matching fingerprints and refusal
results. The extra lead client passed three cases and four allocation
controls outside the group's mutation inputs. The text
client checked 34 skipped operations and 34 substitutions and matched
16 CoreText reflows. Canvas matched 1,024 worker traces and 1,024
pump traces. Its preflight compared 2,000,257 batches and 4,001,255
record lists. Its default library passed 42 cases and the focused and
dependent profiles passed three each. All five Canvas omission checks
failed as intended. These Cargo profiles overlap.

The offline repository check passed all 22 budget regression cases,
issue validation and 2,549 references in 337 LLP documents. It reported
zero errors and zero unchecked references.

## Blockers

* The stock Swift tree has 23,066 lines against a 23,000 ceiling.
  ModuleCarrier.swift contains a static var. Both default suites fail
  `applier_and_swift_stay_within_their_ceilings` and
  `source_limits_and_session_ownership_hold`.
* The full image build reports E0308 at input_order_tests.rs lines
  105, 194, 252, 336, 420 and 498. These calls pass None where take
  expects a bool. The conflicting borrows at navigation_tests.rs:127
  cause E0502. Focused tests cannot establish rung 3.
* Snapshot needs typed scene loans and stable C storage, typed
  Sides values, serialization rules, diagnostics, independent revisions and fixtures.
  The host invokes native callbacks. Gestures still needs typed motion
  events with a lifetime through the next publication or drop.
* Text needs the platform shaper, CoreText holds, keyed RandomState
  hashing and live session output storage. Calls needs typed values,
  job maps, worker lifetimes, capability storage and the Ibex VM.
* Canvas needs the loaded engine, actual acknowledgement capability,
  channels, typed deliveries and accurate roster errors. Its independent
  unfiltered Canvas profile has 17 passes and 24 failures on both sides.
  The inputs build reports E0425 for exact_clock_shown_create_inputs_dialogs
  and E0308 for CoreEngine where CoreDrawing is required. The separate
  forced tool configuration also reports a type mismatch. See the [Canvas report](canvas/REPORT.md).
* Window needs app ownership, wake disposal, live engine layout and
  rollback. Session needs product links, loaders, exchange and capture
  storage, typed settings, full editor dispatch, allocator effects and
  panic and unwind hooks. Some Swift contracts inspect source directly.
* The lane BLOCKERS.md records minimal compiler cases for native owners
  importing executable siblings, borrowed method results, record arena
  slice views and shared sums. The native owners join executable bodies
  in scratch and import only declarations.
