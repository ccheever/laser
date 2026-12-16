# Experimental port of exact-game-2d

Keep shipping Rust. The local branch lane/game-2d contains a mixed
implementation in examples/exact3/game/2d. All 20 source files and all
six examples exercise K. The original crate and its tests are unchanged.

## Independent audit response

The fourth independent verdict was VERIFIED WITH GAPS. The
coordinator confirms every complete row, including atlas.rs.
The reviewer's Darwin host passed the 255 original Wasm tests
and found no mismatch on 3,060,406 additional Rust inputs, but a
TAPI linker failure prevented native and integrated reproduction.
[The response](AUDIT-RESPONSE.md) covers that host failure, the
surviving checked offset mutation and the conditional UV fallback.
The results below are from the lane's macOS arm64 environment.

## Coverage

| Rung | Files | Scope |
|---|---:|---|
| 4 | 0 | Review remains with the coordinator |
| 3 | 52 | 16 complete, 10 partial, 26 replayed test files |
| 2 | 0 | No vector-only rows |
| 1 | 0 | No build-only rows |
| 0 | 17 | Rust-only tests and fixtures |
| Total | 69 | 19,745 physical Rust lines |

A partial row claims only the operation in coverage.csv. Complete
sources are atlas, encode, font, kinds, numbers, pixel, refusal,
report, shader, shapes and sort. The two hash examples and the
lantern, particle and layered pages have complete local request logic.
Their external fixtures, page memory and console remain host services.
K now directs picture startup and chooses the registration mode.
The host retains live handles and a renderer callback.
The native example harness tests the inputs, byte results and sequence.
Browser execution and browser-specific pointer exports were not tested.

## Remaining owners

See BLOCKERS.md for the Rust regions, affected shares, alternatives
tried and exact repro diagnostics. Run python3 repro/check.py in the
check environment. The rendered ids can have identical public values
in distinct histories. All three identity and epoch tests passed.
Rust denied eight private fields and a const call across the binding.

* hud.rs needs the live clip table. sync.rs needs Changes and Records
  with intact payload identity. late.rs needs the same wait subscription
  through cancellation, and pictures.rs needs the live shared Shelf.
* lib.rs needs a registered producer and pass. layers.rs needs the
  texture registrar. The layer and particle shader extensions still
  contain host logic.
* particles.rs needs generation-safe payload allocation and retains FX
  rings. particle_report.rs needs a scoped Reported traversal and FX
  reads. text.rs retains const constructors and custom set handles.
* picture_wait_wasm.rs needs the running game, shelf and renderer.
  K now orders creation and registration. The uploader needs a
  captured renderer loan. Both cfg builds run the actual overlaid page.
* The uncredited tests are ten fixture modules and a Wasm helper,
  plus particle_content, screen_hud and sprites with a case outside K,
  glyph_text and particle_readback with host shader or device behavior,
  and particles with an FX refusal before K installation.

## Reproduction and verification

Run `./check.sh` with the tools, caches, pins and Rust tree described
in [the README](README.md). See [evidence.json](evidence.json) for
the commands and exits. The local run used unmodified tests, offline
locked Cargo and automatic Bun discovery. The compiled overlay emits
unused item warnings. Cargo also warns that both packages have a
picture_wait_wasm example with the same output name. Page tests import
each source by path and the console check uses Cargo's reported artifact.

The clean archive at 7dbb37e7b7 included the crate and base snapshots.
The manifest matched afterward for all 542 entries, including content,
modes and link targets. The Rust-free build, full check and paired
sort produced identical joined source, native archive, Wasm library
and generated bindings. All 196 vendor files matched their providers.
The text snapshot matched 005, 006 and 007.

* Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f and rustc 1.100.1
  ran against Laser 3214567e49a7c269f30b969994aa3e2fde1541a2. The
  merged compiler crates match this pin. Both native and Wasm
  reported 1,008 of 1,516 CheckIr sites approved, leaving 508 checks.
  There are 196 local functions. The full joined archive occupies
  125,016 bytes and the Wasm library 97,653 bytes.
* All 2,240 primary vectors and guards passed in 257 tests on optimized
  native, ASan/UBSan, Pilot and release Wasm. The original encoder
  replay compared 181 actual calls in 94 tests. The
  combined 269 tests passed on unoptimized Wasm with a 1 MiB
  stack. Arithmetic NaNs compare by class. Payload words are exact.
  The deliberately injected address in AddressInPayload can change
  the captured bytes between runs. The primary vectors are stable.
* Each of six Rust optimization levels matched the K library for
  two million anchors and one million projections. No sign differences
  occurred. K chooses negative zero for minimum and positive for
  maximum when opposite signs compete at zero. The oracle allows
  either operand only on such ties.
* The native loops compared 1,048,576 text inputs (1,027,159 admitted),
  1,048,576 reports and 1,048,576 pixel reads from 4,096 images.
  Other checks covered 20 WGSL variants, 19,456 float renderings,
  38 refusals with arguments and 15 original refusal cases in each
  of two builds. The checked atlas profiles ran 50 cases each.
  Plain rustc -O also tested both sides of the wide pixel offset
  boundary for 52 cases. Each profile
  distinguished four injected colours from the black_box fallback.
* The unchanged suites passed 236 2D and 62 tiles tests.
  Two ignored timing fixtures passed on both stock and mixed 2D.
  The ordinary and timing runs saw native calls on 235 of 238 2D
  and 30 of 62 tiles test threads. The extra page harness passed
  eight ready and nine waiting cases. Only the waiting configuration
  ran stationary arrivals and hit both g2_wait and g2_arrived.
* The control reached 165 generated bindings and detected skipping
  each one. The compiled library had 162 call sites to 141 bindings.
  The count table checks 140 observed caller and binding combinations
  by case. The two suites and additional probes reached 152
  bindings directly. Seven helpers run inside K, four exports
  provide constants and two serve the refusal tests.
* The separate wrapper tests compared 244 sort inputs and 48 HUD
  calls with their arguments. They detected 244 removals, 136
  nonnegative-only fallbacks and 24 clip fallbacks. Post-call
  substitutions propagated on 27 anchor cases, three sort keys and
  four validation calls. Encoding controls changed 48 UV coordinates,
  48 individual payload bytes, 32 packed bits and three alpha results.
  The seeded conditional fallback failed all 48 UV substitutions.

## Mutation audit

The 18 intentional nonzero test runs rejected all 283 permanent
edits. Each needed a false return in Pilot. Of 756 failing instances,
mutant 215 also trapped once with “bytes.set(259) out of bounds
(len=259)” on packet_16. Its packet_0 case returned false on all
three arms. No trap or compilation error earned credit.

A nineteenth expected nonzero command exercises the independent
M4 fault in isolation. It requires the observed overflow at 2^64 on
Pilot and both native trap statuses. The unchanged K returned the
same slice error as Rust. See [the response](AUDIT-RESPONSE.md).

The [round four sample](oracle/round4-sweep.tsv) on 3214567e covers
the changed page implementation and the atlas with its new boundary
test. Both controls passed. All 40 page edits and 38 of 40 atlas edits
were refused immediately. No case timed out. The two survivors are
the dimension threshold on line 21 and the redundant y guard on line
153. Both match [the recorded equivalences](mutation-survivors.tsv).
The tool's exit 1 reports those survivors. The following historical
samples still cover the unchanged implementation files.

The [round three sample](oracle/round3-sweep.tsv) reran the then-changed modules
(atlas, examples and text) and four unchanged ones (sort, encode,
kinds and font) on 335a4d45. Of 280 mutations, 270 were immediately
refused, ten survived and none timed out. The six equivalent changes
are three sort edits, the atlas dimension and y guards and a row
height assignment. [The reasons](mutation-survivors.tsv) detail
each one. The two profile switches, text capacity and glyph overflow
each failed a named test after the new cases landed. The earlier
[atlas run](oracle/round3-atlas.tsv) refused 38 of 40 edits. The
dimension check was equivalent. I extracted the other guard into
g2_flat_window and repeated the comparison at its new location.
[All five retries](oracle/round3-recheck.tsv) failed by name and
are permanent seeds. A tool refusal can include a compilation error.
Every retained sample ran its unchanged control first.

Sort and encode used a 69-file subset of the earlier join at
b6a8643bd. Kinds, font, examples and the initial atlas sample used
85c5eef4e. The remaining two samples used 2da793b93. Each reduced
root keeps the selected module and restores its siblings and vector
checks inside the mutated copy. The command runs the affected tests
in release Wasm with Lean and Node.

Under the update 6 exception, the other 14 modules retain their
[previous samples](oracle/round2-sweep.tsv) and
[retries](oracle/round2-recheck.tsv). See the report at bd6fabd56
for the sampling history. The 9d7587d8 samples were superseded by
91ed8193 for particle_report, particles, numbers, sync and refusal.
Shader also ran on 91ed8193. The current positive check and permanent
seeds use 3214567e throughout.

## Repository checks

The aggregate `npm run check` reported ETIMEDOUT and “Gate exceeded
its 60-second budget” after 60.04 s. I left the limit intact. The
four standalone commands specified in the compiler notes all passed.
The budget check covered seven categories, the caps suite passed
22/22, issue format passed and ref-check scanned 337 LLP documents
and 2,288 references in 58,247 files with zero errors or unchecked
references.

## Performance decision

The [isolated sort comparison](oracle/order-round4.csv) gave a paired
median of −0.75% relative to optimized Rust with a 95% interval of
−1.26% to +0.75%. The Rust repeat measured −0.17% [−0.45%, +0.04%].
The [research notes](research.md) give the workload, memory costs,
uncertainty, prior regressions and decision rule. The [integrated
frame comparison](oracle/frames-round4.csv) matched every packet.
The mixed median changes were −3.56% on empty frames, −7.04% for
16,384 particles, −4.38% at lantern tick 50 and +3.50% at tick 80.
Every mixed 95% interval crossed zero. Peak RSS increased by 32 to
144 KiB. Parity is unresolved. Keep shipping Rust.

## Failed attempts retained

The following are the failure outputs and the corresponding fixes.

- stock.log reported "test every_test_file_is_registered ... FAILED"
  and "Bun 1.4.2 is older than the pinned Bun 1.4.5". Selecting the
  installed pinned binary fixed it. The unmodified stock run passed.
- fourth.log reported "AssertionError: 0xffffffff00000000". The
  mutation marker was ambiguous. It now identifies the whole expression.
  fifth.log reported "error[E0432]: unresolved import
  `crate::text::CustomSets`", E0405 and E0425. The adapter cut away a
  trait and helpers. Narrowing the splice restored them.
- sixth.log reported "error: wasm32 Lean certify gate failed
  (1131/1451 sites Lean-certified)". The pending replay now uses a
  bounded loop and checks the final stop. group.log reported
  "[LSR0102] unknown K function `f64_to_u32_sat`". group2.log and
  group3.log reported "undefined symbol: __multi3". BLOCKERS.md
  gives both fixes. reporttest.log reported "[LSR0107] unsupported
  call target in K". Binding the literal first resolved it.
- phys.log reported "[LSR0102] unknown K function `g2_check_layer`".
  The layer checks are now included. examples.log reported "[LSR0105]
  binary operands have different integer types: `u64` and `u32`".
  Use a u64 shift. examples2.log reported "usage of the unsafe
  `no_mangle` attribute". The library probe uses the original body
  without the page export attribute.
- fullclip.log and fullfx.log reported "mutant survived or trapped:
  replacement: found=i" and "mutant survived or trapped: x+w>8192".
  Added a nonzero replacement index and an 8191 plus 1 placement.
  traced.log reported "[LSR0102] unknown K function
  `g2_text_layout_hash`" and six other new symbols during a source
  change. The checker now reads the K suite once for both replays.
- The initial combined unoptimized Wasm mutation driver failed with
  "RuntimeError: memory access out of bounds" in laser_g2_check_shader.
  The optimized per-module driver builds a dependency closure and
  first requires the unmodified tests to pass. The full optimized
  Wasm replay remains mandatory. The revised 1 MiB test stack also passes the combined unoptimized corpus.
- An early formatting pass reported "failed to resolve mod
  `shader`" because the private shader module exists only in scratch.
  Formatting the driver with skip_children preserved the oracle.
- The first selective retry printed "27 tested, 1 survivors". Its
  second kerning comparison was equivalent, as documented at column 40
  of text.lsrk line 28. The first comparison failed on the new AAV case.

## Follow-up fixes and repository gate

* The first page harness build reported five missing K functions in
  g2_arrival after the source changed during the build. Snapshotting
  the adapter beside the joined source fixed that race. A later run
  gave E0308, expected PresentReport, found ViewReport. Each operation
  now consumes its own report.
* The shape fixture reported "wasm32 Lean certify gate failed
  (3423/4339 sites Lean-certified)". Explicit offsets fixed it without
  removing a check. The font call reported "[LSR0109] named argument
  dst: does not match parameter rows of g2_columns". The caller now
  uses rows. The projection window formerly named out is box_words.
* A run at 378c10b8 was stopped with "Terminated: 15" during mutation
  checks when the pin changed. The full run started fresh on 2f0700f0.
  The first standalone ownership probe returned E0463 for render-core
  and asset. Include the compiler-reported dynamic dependency paths
  as in the positive harness.
* auditquick.log stopped at "./reference" after "colour 4 20 1".
  The next Rust error used "range start index 20 out of range for
  slice of length 16". The oracle and K distinguish this from the
  end-index failure for cell four. Both have vectors and native
  adapter assertions.
* A separate scratch cross-check reported "AssertionError" on the
  previous total of 266 mutants. The new DEL mutation raised the
  count to 267. Checking the actual table and vectors against the
  evidence passed. The archive gate itself passed unchanged.
* npm run check passed the budgets, all 22 cap tests, issue checks and
  the LLP reference scan. No push was performed.

## Failures during the first revision

* The red vectors first gave 240/242 and then 239/242. All three
  engines agreed on the failures. See the response at 45fc6467b for test names.
* The first extended sweep stopped at
  "AssertionError: ['test_g2_blit_edges']". Two tests shared a name.
  I renamed the new case and reran the affected controls and samples.
* The forced missing-device discovery run exited 101 before case
  selection. The injected adapter fallback also exited 101 by design.
  The complete missing-device experiment using pinned Bun passed 194
  ordinary 2D cases, one timing case and 44 tiles cases. Its 108
  captured inputs replayed successfully. With an older Bun and no
  compatible installation the registration assertions ran under Node.
  The portable checks ran locally. Linux and browser execution remain
  unverified.

## Failures during the second revision

* The Linux reviewer reported exit 1 before the generated comparisons.
  The four reported signs reproduced the panic (exit 101) when
  supplied to the old Rust match. The host-side match is removed.
* A scratch copy of only the crate lacked base/snapshot and gave
  FileNotFoundError. I restored the snapshot path for the red run.
  Both injected failures then appeared by name in the three-arm
  output. The full archive includes those snapshots.
* The first edit to the trace instrumentation gave a SyntaxError
  in trace.py. I fixed the missing quote before running the controls.
* On the debug bounds line, retry reported “5 tested, 1 survivors”.
  The new placeholder test took the repeat to zero survivors.
  See the response at bd6fabd56 for the input and remaining
  controls. The full application stays in Rust.
* A scratch log check initially asserted that every failing case
  must return false. It found an additional bounds trap on the
  deliberate packet-length inversion, mutant 215. Its packet_16
  case reported "bytes.set(259) out of bounds (len=259)". Its
  packet_0 case independently returned false on all three arms.
  The unchanged gate requires an explicit false result per mutant.
  All 276 had one. Across 746 failing test instances in these
  negative controls there was one trap. No trap earned credit.
* During the compiler rollout a full run reached the captured Wasm
  build and stopped at "wasm32 Lean certify gate failed (2343/3427
  sites Lean-certified)". A standalone remainder probe reported
  "`laser-lean-check` binary not found". The same builds with the
  matching checker passed unchanged. No evidence was taken from the
  interrupted check. The particle_report sample also stopped with
  "the command does not pass on the unchanged copy (exit 1 after 1 s)".
  Nothing was seeded. Its replacement ran all 40 edits.
* The first repository run reported "LLP references and metadata:
  spawnSync python3 ETIMEDOUT" and "Gate exceeded its 60-second
  budget." It overlapped compilation of the frame benchmarks.
  The standalone ref-check passed with 299 LLP documents and
  2,028 references in 45,955 files. It reported zero unchecked
  references and zero errors. Two further npm runs after the frame
  comparison timed out at the same step, including a run at
  2773708cb. All three runs passed budgets, the 22 cap tests and
  issue format. That combined repository gate failed. I
  left its 60-second budget unchanged.

## Failures during the third revision

* Stable rustc rejected cfg!(overflow_checks) with E0658. The
  standalone oracle now supplies each setting explicitly and the
  overlay verifies the workspace profile. The first probe stopped
  with E0433, “could not find g2 in the crate root”. Linking the
  generated binding exposed the actual E0200 mismatch. A seeded F2
  gave exit 1 and “Atlas::colour did not propagate g2_colour for
  cell 0, injected=true”. See [the response](AUDIT-RESPONSE.md).
* “AssertionError: ['g2_admit']” identified a duplicate particle
  helper name. The atlas helper now has its own prefix. The first
  quick run also reported E0061 for a missing g2_colour mode.
  I supplied the checked setting. An early archive run reported
  “UnboundLocalError: local variable 'mode' referenced before
  assignment”. The profile loop now uses a distinct variable.
* The first reduced copy omitted wasm.mjs. The tool returned “the
  command does not pass on the unchanged copy (exit 1 after 2 s)”.
  No credit was taken. I restored the runner. I stopped a development
  dependency warmup and two sweep launchers to limit shared work.
  The second launcher stopped during text. I repeated all 40 text
  mutations. Every sample in the tables has a passing control.
* Two in-progress checks ended with “Terminated: 15” by my request.
  Cargo metadata showed seven example targets after the first
  arrival patch. I moved the module under src in the scratch tree.
  The corrected target list contains the six original examples.
  I restarted again to include the new text and atlas guards.

## Fourth revision and host failures

* The reviewer reported “unknown architecture arm64e.x1-macos”
  from ld64.lld when reading libSystem.tbd. The reviewer could not
  reproduce the full gate. The lane's LLD 22.1.8 environment linked
  both a single-test probe and the actual suite. No SDK or compiler
  changes were made here.
* During the pin transition a source comparison reported “fatal:
  bad object 3214567e49a7c269f30b969994aa3e2fde1541a2”. I fetched
  again and merged e8e8008207. The compiler sources match that pin.
* In scratch, F1 gave exit 1 with “uv did not propagate g2_uv” on
  the first changed coordinate. The focused M4 Wasm replay exited
  1 with “Error: laser_test_g2_colour_wrap”. The isolated three-arm
  control reported 0/1 with the expected checked overflow. These are
  intentional negative tests. The original results remain required.
* The earlier aggregate check also timed out after 60.12 s at
  fcf2da58b. Its standalone budget, 22 cap tests, issue and reference
  runs passed. The older scan covered 328 documents and 2,169
  references in 49,098 files.
