# Experimental port of exact-game-2d

Keep shipping Rust. The local branch lane/game-2d contains a mixed
implementation in examples/exact3/game/2d. All 20 source files and all
six examples exercise K, with full implementation credit for 11 source
files and five examples. The original crate and its tests are unchanged.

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
The full run uses the pinned Bun, Node, Python and Cargo offline and
locked. See evidence.json for individual commands, digests and exits.

* Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, rustc 1.100.1.
  Laser 2f0700f0c59dbe568fb89bcc0548a577065dcede. The native build
  approved 971 of 1,469 CheckIr sites, retaining 498 checks. The 187
  local functions produce a joined native archive of 123,024 bytes
  and Wasm library of 102,393 bytes, including provider code.
* The 1,923 primary vectors and guard tests passed 219/219 on optimized
  native, forced checks with ASan and UBSan, Pilot and release Wasm.
  A second suite used 181 real encoder inputs. Its 80 tests include
  68 repeated guard cases. The combined 231 tests ran unoptimized on
  Wasm with a 1 MiB stack. Arithmetic NaNs compare by class. Copied
  payload bytes retain their exact bits.
* Native differential loops checked 1,048,576 text inputs including
  1,027,159 valid inline strings, plus 1,048,576 report records. Other
  probes compared 20 complete shader variants, 19,456 f32 renderings,
  38 refusal messages and argument lists, and 15 original refusal
  cases through the delivery unit test in each of two configurations.
* The unchanged suites passed 236 2D and 62 tiles cases. Two ignored
  2D timing tests passed separately. Observations after the raw call
  cover 235/238 2D and 30/62 tiles test threads. Each of six example
  probes passed twice, with and without waiting. Only the waiting
  configuration reached both g2_wait and g2_arrived. The generated
  binding smoke test observed all 160 functions and rejected the
  visit count when all 160 entries returned early.
* Each of 260 seeded changes had to produce a specific false result in
  Pilot. The 17 nonzero test exits in that part of the run are expected.
  None of these 260 was credited on a compile error or a trap.

## Mutation audit

The separate kmutate tool ran each local module in its own copy using
./check.sh mutant with G2_MODULE set. The driver joins the implementation
and evaluates the affected test closure with the committed vectors.
The latest samples per file span the 378c10b8 and 2f0700f0 runs.
Of 840 mutations in oracle/steer-sweep.tsv, 812 were refused initially,
27 survived and one timed out. A tool refusal may include a compiler
error. The follow-up on 2f0700f0 tried each non-equivalent position,
including duplicate tokens on one line. All 24 gave named Wasm test
failures. See oracle/steer-recheck.tsv and mutation-survivors.tsv.
Changing the HUD outer loop comparison on line 101 to include the end
of input timed out after 45 seconds and remains unclassified. HUD is
partial. The historical first sweep and retry tables remain available.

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
Production Rust can inline. Neither integrated timing nor peak memory
has established parity. research.md describes temporary allocations
and the next whole-view comparison. No adoption or independent review.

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
* npm run check passed the budgets, all 22 cap tests, issue checks and
  the LLP reference scan. No push was performed.
