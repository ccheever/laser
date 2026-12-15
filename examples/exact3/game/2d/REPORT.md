# Experimental port of exact-game-2d

Keep shipping Rust. The local branch lane/game-2d contains a mixed
implementation in examples/exact3/game/2d. All 20 source files and all
six examples exercise K, with full implementation credit for 11 source
files and five examples. The original crate and its tests are unchanged.

## Seven audit checks

1. Rebuilt and reran on Laser 2f0700f0 and rustc 1.100.1. No game/2d entry appeared in SILENT-FINDINGS.md.
2. Archived the entire repository at 1ba9a2115 with `git archive HEAD | tar -x -C "$archive"`. All 26,763 entries matched afterward. Tested macOS arm64 only. Linux x86-64 remains unverified.
3. `env -u RUST_TREE ./check.sh build` passed for native and Wasm in that archive.
4. All 162 individual skips were detected. Per-case checks cover 178 cases in 25 files and both configurations of the separate delivery test.
5. The inventory matches 69 distinct Rust files and 19,745 newlines. All test files with credit are replayed. The run records its actual tool versions.
6. Rust vectors exercise competing glyph errors, zero dimensions, overflow before grid errors and both bounds panic messages. Oversized counts are checked before conversion.
7. All 21 module controls passed. Of 840 seeded edits, 829 were refused immediately. The 11 survivors are accounted for below, with zero timeouts.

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
report, shader, shapes and sort. The hash examples and the lantern,
layered and particle page examples have complete local request logic.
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
* picture_wait_wasm.rs needs the running game, shelf and renderer.
  The two cfg builds both run K's specification and completion sequence.
* The uncredited tests are ten fixture modules and a Wasm helper,
  plus particle_content, screen_hud and sprites with a case outside K,
  glyph_text and particle_readback with host shader or device behavior,
  and particles with an FX refusal before K installation.

## Reproduction and results

Run ./check.sh from the crate. The runner takes the compiler, Lean
checker, cache directories, Rust sources and pins from the environment.
The full run uses pinned Bun, Node and Python. Cargo runs offline and
locked. See evidence.json for individual commands, digests and exits.

* Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, rustc 1.100.1.
  Laser 2f0700f0c59dbe568fb89bcc0548a577065dcede. The native build
  approved 973 of 1,481 CheckIr sites, retaining 508 checks. The 189
  local functions produce a joined native archive of 123,712 bytes
  and Wasm library of 102,990 bytes, including provider code.
* The 2,210 primary vectors and guard tests passed 238/238 on optimized
  native, forced checks with ASan and UBSan, Pilot and release Wasm.
  A second suite used 181 real encoder inputs. Its 81 tests include
  69 repeated guard cases. The combined 250 tests ran unoptimized on
  Wasm with a 1 MiB stack. Arithmetic NaNs compare by class. Copied
  payload bytes retain their exact bits.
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
* Each of 267 seeded changes had to produce a specific false result in
  Pilot. The 17 nonzero test exits in that part of the run are expected.
  None of these 267 was credited on a compile error or a trap.

## Mutation audit

The separate kmutate tool ran each local module in its own copy using
./check.sh mutant with G2_MODULE set. The driver joins the implementation
and evaluates the affected test closure with the committed vectors.
On 2f0700f0 all 21 unchanged module runs passed. The 840 new edits in
oracle/audit-sweep.tsv produced 829 initial refusals, no timeouts and
11 survivors. The sweep script exited 1 because of those survivors.
Eight have whole-edit equivalences. Two lines contain repeated operators
with an equivalent position and a distinguishable one. The remaining
edit admitted DEL into the printable range. With the updated HUD vectors
the three distinguishable positions failed by name in Wasm. See
oracle/audit-recheck.tsv for positions and mutation-survivors.tsv for
equivalences. A tool refusal may include a compile failure.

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

The binding trace is a sample of first calls on the named test thread.
The AddressInPayload fault injects the low address bits into the input.
Keep the captured bytes and compare within the run. A fresh capture
can have a different SHA. The primary vectors have no such dependence.

## Performance decision

./check.sh bench ran 21 rotating triples of 524,288 sort calls on a
shared 65,536-byte corpus with an eight-byte digest and no per-call
heap work. On this machine K's paired median relative to optimized
Rust was −1.61%, bootstrap 95% interval −2.05% to −1.03%. The Rust
repeat was 0.00% with interval −0.19% to +0.18%. Earlier intervals
included zero. See oracle/paired.csv, oracle/order-first.csv and
oracle/order-second.csv. The measurement forces a call boundary.
Production Rust can inline. The archive repeat in oracle/order-audit.csv
measured −1.26% with a 95% interval of −1.69% to −0.99%.

The optimized frame comparison used 21 rotating triples per workload,
10,000 frames per process, uninstrumented bindings and equal packet bytes.
The mixed 16,384-particle path regressed 10.03% with a 95% paired
interval of +2.90% to +26.57%. Median peak RSS rose from 4,512 to 4,656
KiB. The empty frame and lantern ticks 50 and 80 remain unresolved.
See oracle/frames.csv and research.md for control timings, process
memory and uncertainty on the shared machine. No adoption or independent
review.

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

The branch comparison with `git diff --check` flags an existing trailing
blank line in each of the vendored game/core files delivery/reader.lsrk,
pose/math.lsrk and tree/index_types.lsrk. All three match their upstream
copies byte for byte. The comparison excluding vendor is clean.
