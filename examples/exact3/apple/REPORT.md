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
The coordinator still needs to integrate the lane into the shared branch.

| Clean checkout | Seconds | Exit | ABI functions on each target |
| --- | ---: | ---: | ---: |
| 9103dc16d5 with the patch through b981a7e6e4, Python 3.14.6 | 72.140 | 0 | 771 |
| Local merge of 31a620780c and b981a7e6e4, Python 3.14.6 | 86.050 | 0 | 771 |
| Same merge with fresh outputs, Python 3.9.6 | 99.850 | 0 | 771 |
| 9103dc16d5 with the patch through 5a84efcf93 | 49.619 | 0 | 771 |
| Local merge of 31a620780c and 5a84efcf93 | 49.664 | 0 | 771 |
| Local merge of 31a620780c and 03f1bf9994 | 54.071 | 0 | 771 |
| Local merge of 9103dc16d5 and 332573b9ce | 64.070 | 0 | 771 |
| 9103dc16d5 with the ten-file build patch | 56.376 | 0 | 771 |

Every checkout stayed clean. The guarded trace recorded 22 Lean release
builds per run. Both outputs included all 760 ABI functions from
the component sources. They also included the additional provider
exports. The combined source, native archive and Wasm module were
byte-identical across checkouts. Lean approved 11,932 sites per target
and left 8,857 runtime checks. Forcing either final compilation to exit 73
in a directory with previous outputs made the build exit 1 and discard
the stale result. The compiler was 3214567e, Exact3 was fa6a2bcc and
rustc for the separate comparison was 1.100.1 on macOS arm64.

The coordinator's audit at 9103dc16d5 stopped at
`vendor/scene/pixel_grid.lsrk` and attempted a link with 15 archives.
The complete patch through b981a7e6e4 also applies to 31a620780c and
produces the exact tree of the local merge. It changes only lead files.
Separate runs with a changed snapshot, Canvas or session provider now
reject the file, remove old outputs and skip the incomplete link.

An incomplete window manifest previously passed with 19 archives and
770 exports. Every group now has to supply its complete archive list.
The same omission made the build exit 1 before either final compilation
or the link, even with a prior successful build on disk. The independent
manifest check rejected 20 omissions, 20 duplicates and 20 substitutions.

[Build evidence](build-evidence.json) records trees, hashes and
[provider revisions](oracle/provider-pins.json). Five vendored files in
snapshot, Canvas and session still match aa4e82d684. The runner checks
the upstream release digest before using the earlier copy in scratch.
All five altered copies failed a separate control. The Python 3.9 fix
checks vector lengths before pairing inputs with answers. Six answers
passed and five or seven failed. Conflicting K definitions and a lost
export were also rejected. [Research](research.md) records earlier
failed builds, ownership changes and previous compiler experiments.

## Coverage

[GROUPS.tsv](GROUPS.tsv) partitions all 47 files and 15,921 Rust lines
exactly once. The [lead ledger](coverage.csv) covers the five completed
sources and two replayed tests. The eight staffed directories retain
their own ledgers. The snapshot writer superseded the lead's earlier
implementation at the merge through 9103dc16d5.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 0 | 2 | 311 |
| 1 | 1 | 1,500 |
| 2 | 44 | 14,110 |
| 3 or 4 | 0 | 0 |

Ten complete sources account for 874 lines. Seven replayed tests
account for 1,689 lines. The 28 partial files include 13,047 lines,
including their unported portions. The two untouched files are the
product and native event tests. The latter post directly to the engine.
The gesture writer retains rung 1 for gestures.rs. Its extra joined
checks do not change that claim.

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
The snapshot group separately passed 275 cases on each backend and
detected all 15 omitted calls and all 15 altered results. All 15 restored
answers matched. Its native profile recorded 77 session passes, two
failures and 29 dependent passes on each side.

The earlier nine-pair selector benchmark measured a median of 2.115917 ms
for K and 1.761417 ms for Rust per million calls. The registry used 40
bytes. A second paired run peaked at 5,619,712 bytes RSS. See
[research.md](research.md) for workloads and measurement limits.

### End-to-end run

The final `./check.sh` on system Python 3.9.6 took 18 minutes 55 seconds
and returned 0 for
**matched stock failures**. The [combined evidence](combined-evidence.json)
keeps the raw failures of the lead, gesture and native checks. It also
records the successful 20-archive native smoke test and both joined
Lean builds. The joined K, native archive and Wasm module each matched
the clean fleet build byte for byte. Changing either reported target,
a test name, the source location of an image error, a gesture failure
or a result control caused the comparison to fail. All seven altered
reports were rejected.

| Group | Cases per backend |
| --- | ---: |
| Lead | 372 |
| Snapshot | 275 |
| Gestures, including three lead cases | 220 |
| Text, including the bucket guard | 509 |
| Canvas | 551 |
| Calls | 155 |
| Window, including 65 controller cases | 282 |
| Session | 621 |
| Contracts | 126 |
| Group total | 3,111 |
| Record relays, shared modules and session providers | 62 |
| Total | 3,173 |

These counts are for each of native O3, ASan/UBSan, Pilot and Wasm.
The repeated join of the 22 shared cases adds no new cases. All 33
frozen records crossed module boundaries by value, edit and arena and
passed the native record-slice checks. Storage comparisons matched
6,561 turn histories, 25 intent pairs and 132 wake lifetimes.

The joint native run passed 50 focused cases on each side. Omitting
either side of the visitor handoff failed the intended session test.
The two revision catalogues matched 1,224 checks, 66 core loans
and 68 image loans. The [gesture sample](oracle/gesture-sweeps.json)
refused all 144 faults after adding bounded-memory cases. The text
client checked 34 skipped operations and 34 substitutions and matched
16 CoreText reflows. Canvas matched 1,024 worker traces and 1,024
pump traces. Its default library passed 42 cases and the focused and
dependent profiles passed three each. All five Canvas omission checks
failed as intended. These Cargo profiles overlap.

The offline repository check passed all 22 budget regression cases,
issue validation and 2,475 references in 337 LLP documents. It reported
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
* Snapshot needs typed scene loans and stable C storage, the generated
  Sides data, validation, diagnostics, independent revisions and fixtures.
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
