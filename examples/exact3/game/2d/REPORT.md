# Experimental port of exact-game-2d

The crate remains a mixed implementation. Keep shipping Rust. The
branch is lane/game-2d. The implementation, oracle, interface table,
coverage manifest, study and evidence live in examples/exact3/game/2d.
The lane copies of REPORT.md and BLOCKERS.md accompany the handoff.

## Coverage at the pinned Rust revision

| Rung | Files | Basis |
|---|---:|---|
| 4 | 0 | No independent review in this lane |
| 3 | 44 | 3 complete and 17 partial source files, plus 24 replayed test files |
| 2 | 5 | 2 complete hash examples and 3 partial page packet writers |
| 1 | 0 | No build-only rows |
| 0 | 20 | 19 test or fixture rows and the host picture-wait example |
| Total | 69 | 19,745 Rust lines verified by file and length |

A partial row's rung belongs to the operation described in coverage.csv.
Only encode.rs, sort.rs and kinds.rs have all their work in K among
source files. The two complete examples are text_layout_hash.rs and
text_layout_hash_wasm.rs. Their console and scalar ABI are host ports.
The three measuring pages share a K packet encoder. The scene and
browser allocation are still external.

Three 2D tests contain no observed K input. The Placed size check in
particle_content.rs and the clip lifecycle in screen_hud.rs address
render-core. The arc-track case in sprites.rs is a diagnostic. The
mixed tests in fixes, glyph_text, particle_readback, particles and
review have cases without a proven substantive K path. Ten fixture
modules and the particle_arrival Wasm runner have no separate replay
claim. The other 24 test rows name the exercised boundary. The
delivery unit file runs in its own two configurations.

## Checks

Run from the crate directory with the lane environment sourced.
The full command is ./check.sh. A clean build needs the compiler and
Lean checker, the two cache variables, Rust source at RUST_TREE,
the pinned Rust toolchain, Python, Node and the pinned Bun. The build
subcommand omits Rust input. Commands and digests are in evidence.json.

- Rust fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, rustc 1.100.1.
  K 378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe from compiler-pin.
- The Lean native build approved 532 of 908 sites with 376 residual
  checks. The joined K library contains 104 g2 functions. The native
  archive occupies 79,976 bytes and the Wasm module 66,567 bytes on
  this machine. Artifact sizes are separate from runtime allocation.
- The main replay uses 1,830 Rust vectors. It runs 165 tests on
  optimized native, forced checks with ASan and UBSan, Pilot and Wasm.
  Another 185 first-encoder inputs from the Rust suites run through
  the original encoder, then K, in 12 more tests. The supplemental
  suite repeats 22 guard tests. Do not sum the suites as unique cases.
- The native shader probe compares all bytes in 20 variants. The
  delivery harness compares 38 codes with ordered arguments and runs
  the unchanged unit test in normal and deliberately seeded builds.
  The hand-seeded check requires a named failing Pilot result for
  each of 250 edits. See the mutation section for the separate sample.
- Unchanged Cargo tests run in an overlay using --offline --locked.
  236 2D cases and 62 dependent tiles cases passed. Both ignored 2D
  timing fixtures passed separately. The binding trace saw K on 235
  of 238 2D test threads and 29 of 62 tiles test threads. The complete
  testcase list is in oracle/visits.tsv. An entry alone does not prove
  every part of a case entered K.
- The two native runs of the original picture_wait_wasm example check
  count and tint. Only the waiting build must reach g2_wait and
  g2_arrived. This supplies the runtime evidence for late.rs. The
  regular Rust suites never call these two bindings. Browser size,
  dead-code stripping and browser execution remain unverified.

## Mutation study

The development sweep with ./oracle/sweep.sh sampled 817 edits across
all 21 modules. Its initial output included 757 refusals, 57 survivors
and three timeouts. See oracle/sweep-first.tsv. The tool admits a
nonzero exit as a refusal. It has a weaker failure criterion than the
hand-seeded check. Recheck survivors after extending the tests with
python3 oracle/retry.py oracle/sweep-first.tsv. The retry tests every
matching token when a source line contains multiple occurrences.
The equivalence arguments in mutation-survivors.tsv distinguish
specific columns. The retried set also contained 57 positions, including
additional positions and excluding equivalent edits. All 57 were refused
by named Wasm checks. See oracle/recheck.tsv. The three timed-out edits change the text continuation
flag and the two HUD loop tests. They remain unclassified. The sample
does not establish exhaustive fault coverage.

## Repeatability and repository checks

The first-input trace changes at one case across runs. In
tests/sprites.rs the case check9_seeded_address_in_payload_is_refused
sets AddressInPayload. The Rust fault injects the low 32 bits of the
producer address. The replay keeps those bits and checks the original
encoder on that same input. Expect the digest of captured.txt to
change on a fresh run. The separate primary vectors are deterministic.

npm run check passed the seven budget categories, all 22 cap tests,
issue format and the reference scan of 271 LLP documents with 1,430
references, zero errors and zero unchecked references.

## Benchmark and adoption

./check.sh bench measures 524,288 mixed sort operations per arm, with
a 65,536-byte shared corpus, eight-byte digest and no heap work inside
the measured calls. The second run of 21 rotating triples found a
paired median of −0.87% against optimized Rust. The 95% paired bootstrap
interval is −8.13% to 0.00%. The repeat Rust control gave −0.03%
with interval −0.55% to +0.46%. See oracle/order-first.csv and
oracle/paired.csv. Shipping Rust can inline. The microbenchmark forces
a call boundary. There is no whole-frame timing or peak memory result.
Parity and adoption are unresolved. The study lists the actual staging
sizes for text, HUD, clip and parallax paths and the comparisons to
run after integration.

## Remaining owners

See BLOCKERS.md for reproducers and file groups. The borrowed public
record and Wasm arena limitations block a direct shared retained store.
Rust owns backing allocations and typed constructors. Render-core
does not yet supply a K producer, registration, changes, records,
report or full token lifetime. The Rust shelf, per-view maps, live FX
history, uploads, projection, dynamic shader callbacks, core panic
transport and browser runners still participate. A token registry and
indexed command stream are a possible incremental path. The current
work has not implemented a complete owner protocol. The next integration
step is agreement with render-core on identity, publication, cancellation
and release before replacing the retained stores. No shared types
were forked. No compiler or reference source was edited.

No reviewers or other agents were used under the lane instructions.
The coordinator owns independent review and rung 4.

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
  Wasm replay remains mandatory. The unoptimized stack issue is open.
- An early formatting pass reported "failed to resolve mod
  `shader`" because the private shader module exists only in scratch.
  Formatting the driver with skip_children preserved the oracle.
- The first selective retry printed "27 tested, 1 survivors". Its
  second kerning comparison was equivalent, as documented at column 40
  of text.lsrk line 28. The first comparison failed on the new AAV case.

A fresh kmutate run on the revised shader reported "40 seeded, 40
refused, 0 timed out, 0 SURVIVED". All 49 game provider files and
the base 004 text helper matched their provider snapshots byte for byte.
