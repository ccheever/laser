# Experimental port of exact-game-2d

Keep shipping Rust. The local branch lane/game-2d contains a mixed
implementation in examples/exact3/game/2d. All 20 source files and all
six examples exercise K, with full implementation credit for 11 source
files and four examples. The original crate and its tests are unchanged.

## Independent audit response

The second verdict was REFUTED. A narrow third check remains with
the coordinator. See [the response](AUDIT-RESPONSE.md) for failing
inputs, controls, the compiler checks and their limits. This report
gives local results on macOS arm64. I could not run a Linux x86-64
executable here.

The Rust tie probe and its ABI argument are gone. K chooses negative
zero for an equal minimum and positive zero for an equal maximum when
the two operands are opposite zeros. The oracle permits either Rust
choice at that tie. The adapter checks now substitute alternate
post-call values and examine compiled library callers for unused results.

## Coverage

| Rung | Files | Scope |
|---|---:|---|
| 4 | 0 | Review remains with the coordinator |
| 3 | 52 | 15 complete, 11 partial, 26 replayed test files |
| 2 | 0 | No vector-only rows |
| 1 | 0 | No build-only rows |
| 0 | 17 | Rust-only tests and fixtures |
| Total | 69 | 19,745 physical Rust lines |

A partial row claims only the operation in coverage.csv. Complete
sources are atlas, encode, font, kinds, numbers, pixel, refusal,
report, shader, shapes and sort. The two hash examples and the
lantern and layered pages have complete local request logic.
Their external fixtures, page memory and console remain host services.
The picture-wait page still constructs a live application on the host.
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
* particles_wasm.rs retains the cfg-selected Rust arrival helper and
  its frame encoding and browser allocation. Its ordinary frame and
  report entry points execute K on the host.
* picture_wait_wasm.rs needs the running game, shelf and renderer.
  The two cfg builds both run K's specification and completion sequence.
* The uncredited tests are ten fixture modules and a Wasm helper,
  plus particle_content, screen_hud and sprites with a case outside K,
  glyph_text and particle_readback with host shader or device behavior,
  and particles with an FX refusal before K installation.

## Reproduction and results

Run ./check.sh from the crate. The runner takes the compiler, Lean
checker, cache directories, Rust sources and pins from the environment.
The full local run uses pinned Bun, Node and Python. Cargo runs offline and
locked. See evidence.json for individual commands, digests and exits.

A clean archive of 591c46bdf built native and Wasm with RUST_TREE
unset, then ran the full check with automatic Bun discovery. The
manifest of 47,967 entries matched afterward, including modes,
content hashes and link targets. All 196 vendored files match the
merged tree. The text copy matches snapshots 005 and 006.

The archive includes origin/port/exact3 at 0b618a2e6. At the
time of this run the new compiler commit was on origin/compiler-next
only. The executable and checker came from the coordinator's update
5 environment. The archive's compiler sources still precede that
pin. No compiler source changes were made in this lane.

* Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, rustc 1.100.1.
  Laser 91ed8193ec878057442a32463ff2c33e4a7b57be. The native build
  approved 984 of 1,489 CheckIr sites, retaining 505 checks. The 191
  local functions produce a joined native archive of 124,032 bytes
  and Wasm library of 96,608 bytes, including provider code.
* The 2,237 primary vectors and guard tests passed 251/251 on optimized
  native, forced checks with ASan and UBSan, Pilot and release Wasm.
  A second suite used 181 real encoder inputs. Its 89 tests include
  77 repeated guard cases. The combined 263 tests ran unoptimized on
  Wasm with a 1 MiB stack. Arithmetic NaNs compare by class. Copied
  payload bytes retain their exact bits.
* At each of six Rust optimization levels the same K library matched
  two million special-value HUD placements and one million projections.
  No sign differences occurred here. In separate scratch replays,
  seven alternate signs at mixed-zero ties were accepted. Three
  wrong signs at same-sign zeros failed named Wasm tests.
* Native differential loops checked 1,048,576 text inputs including
  1,027,159 valid inline strings, 1,048,576 report records and
  1,048,576 pixel reads from 4,096 generated RGBA images. Other
  probes compared 20 complete shader variants, 19,456 f32 renderings,
  38 refusal messages and argument lists, and 15 original refusal
  cases through the delivery unit test in each of two configurations.
* The unchanged suites passed 236 2D and 62 tiles cases. Two ignored
  2D timing tests passed separately. Observations after the raw call
  cover 235/238 2D and 30/62 tiles test threads. Each of eight extra
  probes passed twice, with and without waiting. Only the waiting
  configuration reached both g2_wait and g2_arrived. The generated
  binding control observed all 162 functions and rejected all 162
  individual bypasses. The original suites and extra probes together
  reached 149 distinct bindings. Seven K helpers are called internally,
  four supply Rust constants and two serve the delivery checks.
* Each of 276 seeded changes had to produce a specific false result in
  Pilot. The 18 nonzero test exits in that part of the run are expected.
  None of these 276 was credited on a compile error or a trap.
* The 140 observed combinations of wrapper and binding are checked
  per test. Of 244 sort and 48 HUD calls with verified arguments,
  the negative controls rejected 244 full removals, 136 nonnegative
  fallbacks and 24 clip fallbacks. A separate experiment removed
  one rekey and one clip visit from copies of the count table.
  Both failed with "adapter calls changed" while leaving all
  binding names in the original trace intact.
* The compiled library check saw 162 call sites to 141 distinct
  bindings. All returned scalars had a use. The negative driver
  made 54 live calls to the anchor wrapper and distinguished every
  one of the 27 injected-answer cases from a fallback that discarded
  K. Three sort substitutions and four validation substitutions
  propagated. The reviewer's F1 forced the runtime driver to exit
  1 and independently failed the MIR check.

## Mutation audit

The separate kmutate tool ran each local module in its own copy using
./check.sh mutant with G2_MODULE set. The driver joins the implementation
and evaluates the affected test closure with the committed vectors.

The [second-round sample](oracle/round2-sweep.tsv) has 40 edits per
module. All 21 unchanged controls passed in the retained runs.
Of 840 edits, 830 were refused immediately and ten survived.
No case timed out. Seven edits are equivalent for the whole line.
On particle_report.lsrk line 28 only column 12 is equivalent. See
[the reasons](mutation-survivors.tsv). A new report test covers the
debug placeholder case. Layout now checks invalid size and gap
before decoding. The [retry](oracle/round2-recheck.tsv) tested all
seven remaining positions, including five on the report line.
All failed named Wasm tests. The [guard replays](oracle/round2-guards.tsv)
include M3, M10, the two tie branches and status propagation.
An immediate tool refusal can include a compiler error.

I ran the sample on the implementation and vectors at dff6893bb.
The first five modules used the full crate copy. To reduce copy
traffic for the rest, I retained only the 69 files used by the
mutation command. Each file matched that commit byte for byte.
The early samples used 9d7587d8. I repeated particle_report,
particles, numbers, sync and refusal on 91ed8193 after the update.
The earlier refusal sample recorded the line 226 edit as refused
in zero seconds. The rerun accepted it. Exact fractions confirm
that the two intervals each contain 1.1754944e-38 and exclude both
seven-digit neighbours. The other repeated edits had identical outcomes.
Shader and examples ran after the checker arrived. The retry and
the full positive and negative gate used 91ed8193.

### Previous rounds

The previous oracle/post-sweep.tsv
records 823 immediate refusals and 17 survivors in 840 attempts.
The sweep exited 1. No case timed out. Seven survivors are whole-edit
equivalences. See mutation-survivors.tsv for those proofs and the two
position-specific exclusions. Retrying each distinct remaining position
gave 13 named Wasm failures and zero survivors in oracle/post-recheck.tsv.
A tool refusal may include a compile failure. Every retry here reached a
named test. The separate oracle/independent-recheck.tsv records named
failures for all 12 mutations in the review, including the revised
minimum helper. Prior samples and rechecks remain historical data.

The previous samples per file span the 378c10b8 and 2f0700f0 runs.
Of 840 mutations in oracle/steer-sweep.tsv, 812 were refused initially,
27 survived and one timed out. A tool refusal may include a compiler
error. The follow-up on 2f0700f0 tried each non-equivalent position,
including duplicate tokens on one line. All 24 gave named Wasm test
failures. See oracle/steer-recheck.tsv and mutation-survivors.tsv.
Changing the HUD outer loop comparison on line 101 to include the end
of input timed out after 45 seconds in that round. The new scan progress
guard makes the same change fail the empty-input test. The count cap on
the same line is a separately documented equivalent edit. HUD is partial.

The membership trace records first calls on the named test thread.
The separate count table includes repeated calls.
The AddressInPayload fault injects the low address bits into the input.
Keep the captured bytes and compare within the run. A fresh capture
can have a different SHA. The primary vectors have no such dependence.

## Performance decision

On 91ed8193 the isolated [sort comparison](oracle/order-round2.csv)
measured −8.10% [−8.17%, −2.54%] against optimized Rust. The Rust
repeat measured −0.01% [−0.69%, +0.49%]. In the [integrated comparison](oracle/frames-round2.csv)
all packet bytes matched. At 16,384 particles the mixed path measured
−5.09% [−12.78%, +5.16%]. Median peak RSS was 4,512 KiB for Rust
and 4,640 KiB for the mixed process. See [the research notes](research.md)
for all four workloads, paired 95% intervals and the Rust controls.
Parity across the workloads remains unproven. Keep shipping Rust.

### Earlier comparisons

./check.sh bench ran 21 rotating triples of 524,288 sort calls on a
shared 65,536-byte corpus with an eight-byte digest and no per-call
heap work. On this machine K's paired median relative to optimized
Rust was −1.61%, bootstrap 95% interval −2.05% to −1.03%. The Rust
repeat was 0.00% with interval −0.19% to +0.18%. Earlier intervals
included zero. See oracle/paired.csv, oracle/order-first.csv and
oracle/order-second.csv. The measurement forces a call boundary.
Production Rust can inline. The archive repeat in oracle/order-audit.csv
measured −1.26% with a 95% interval of −1.69% to −0.99%.
The post-fix rerun in oracle/order-post.csv measured −2.49%
[−2.93%, −1.93%] and the Rust control −0.14% [−0.24%, +0.01%].

The pre-audit optimized frame comparison used 21 rotating triples per workload,
10,000 frames per process, uninstrumented bindings and equal packet bytes.
The mixed 16,384-particle path regressed 10.03% with a 95% paired
interval of +2.90% to +26.57%. Median peak RSS rose from 4,512 to 4,656
KiB. The empty frame and lantern ticks 50 and 80 remain unresolved.
See oracle/frames.csv and research.md for control timings, process
memory and uncertainty on the shared machine. Rust remains in production.
The independent audit assessed correctness and ownership.

After the audit fixes I ran the same four workloads twice with the
new library. All frame packets matched. The 16,384-particle result
was +4.74% [−1.96%, +33.61%] with 112 KiB additional peak RSS, then
−2.62% [−4.25%, −0.09%] with 96 KiB additional peak RSS. The first
run overlapped the repository check. The second used the same binaries
without other lane-local work. Neither the empty workload nor either
lantern workload established parity. See oracle/frames-post.csv,
oracle/frames-post-repeat.csv and research.md. Keep shipping Rust.

## Failed attempts retained

The original terminal logs remain in the lane scratch directory.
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
  engines agreed on the failures. See AUDIT-RESPONSE.md for test names.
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
  See [the response](AUDIT-RESPONSE.md) for the input and remaining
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
  issue format. The combined repository gate remains failed. I
  left its 60-second budget unchanged.
