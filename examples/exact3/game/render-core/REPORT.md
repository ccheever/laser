# Render core lead integration

The schema was frozen in 5e03c9cd. The original plan landed in
55adc112. GROUPS.tsv now partitions all 128 files among 13 groups of
850 to 5,670 Rust lines. Schedule is done. The lead owns storage.
The eleven remaining seats are coordinator assignments. Read
LEAD-NOTES.md for group requests and integration decisions. Keep
shipping Rust. The whole renderer is incomplete.

## Coverage at the Exact3 pin

| Highest rung | Sources | Tests and fixtures | Files | Rust lines |
|---|---:|---:|---:|---:|
| 0 | 48 | 72 | 120 | 39,039 |
| 1 | 0 | 0 | 0 | 0 |
| 2 | 1 | 0 | 1 | 839 |
| 3 | 4 | 3 | 7 | 1,538 |
| 4 | 0 | 0 | 0 | 0 |
| Total | 53 | 75 | 128 | 41,416 |

The completed sources are schedule.rs, depth_fit.rs and mirror.rs.
The four lit_scheduled and three post_baseline cases ran through the
adapter. The three baseline cases were also rerun with visible output
to verify the Metal readback. They count only once. K owns generation
of dirty ranges, storage size requests, fill and retryable publication.
The adapter supplies backing storage up to the u32 slice limit.

## Latest joined run

The last complete overlay at a4758abd checked 428/428 sites on
native64 and Wasm for schedule, mirrors and order. All 98 native
imports and 484 fields passed. Schedule passed nine tests and caught
54 mutations. Storage passed eleven, caught 75 mutations and matched
401 vectors plus 4,000 edits. The three original span cases ran against
K. The joined overlay passed 500 render-core tests and 236 exact-game-2d
tests with ten ignored. One selected post test passed.

The new pose page and free-run work passed 16 local tests in three
arms and Wasm, including 22 page and 120 pool vectors. The native
comparison adds 2,048 page edits and 8,192 allocations and releases.
A build with compiler 378c10b8 and system ar passed 510/510 sites
on both targets. See evidence.json for the last complete suite.

With empty loans elided, frames cost 14.72% more than shipping Rust.
The integrated list is 14.40% faster than shipping Rust and 65.46%
slower than Rust with batched writes. Keep shipping Rust. See
research.md and storage/research.md for controls and intervals.

## Schedule handoff checks

* `./check.sh build` passed with LANE_ROOT, RUST_TREE and KPORT unset.
  It built the native units with shared imports, the joined release
  library and Wasm. Compiler dc92ac9b, Exact3 fa6a2bcc.
* `./check.sh` verified 28 functions. Lean approved 81/81 sites with
  zero residuals. Nine of nine tests passed on release, ASan/UBSan,
  Pilot and Wasm. 590 Rust inputs agreed plus 64 final tile rows.
  Each of 54 seeded mutations caused an output test to fail.
* With the K slice replacing the original bodies, the 38 Cargo programs
  passed 736 tests, failed zero and ignored ten. Render-core passed 500
  and ignored eight. Exact-game-2d passed 236 and ignored two. One extra
  exact-game-post cinematic case passed, with 81 other cases filtered.
  Tests under tests/ were compared byte for byte. The shipped sources
  were never edited. Commands, host, pins and counts are in evidence.json.
* `./check.sh profile` found 65 boundary calls per frame before composition
  and 42 after it. `./check.sh bench` checked equal outputs and retained
  21 paired samples per workload after three warmups. The composed frame
  ran 25.15% slower than shipping (95% interval +19.92% to +32.51%).
  Median peak RSS was 3,522,560 bytes per arm. Builder and fit regressed
  against shipping. Projection and matched fit parity remain unresolved.
  See research.md for raw pairs, uncertainty and memory costs.
* `npm run check` passed the repository budgets, 22/22 regression cases,
  issue formatting and LLP references and metadata.

## Blockers and next integration

* The eleven other groups have exclusive assignments. Outstanding rows
  await values, keys, spatial, assets, records, producer, device,
  arrival, sync, passes and frame. Coverage identifies each pending
  path. Rejoin them in PLAN.md order. Replace RC_SCREEN_DEPTH when
  values supplies the view constant. No other temporary dependency
  implementation is used.
* Native record parameters across modules still fail LSR0203. The K
  implementation uses scalars for those calls and joins the ABI, replay
  and Wasm builds. The verifier needs explicit maximum offsets after
  checked products. BLOCKERS.md includes both small reproductions.
* The Rust adapter cannot provide const evaluation for callers building
  arbitrary passes. Only SCHEDULE uses a build-time result from K.
* Performance does not justify adoption. Rung 4 remains open. The lane
  brief bars agents, reviewers and remote work. No substitute reviewed it.

## Earlier failures and fixes

The following are excerpts from failed runs. All affected checks were
rerun after fixes. Absolute scratch prefixes are omitted.

* Apple ar printed `ar: illegal option -- D` and
  `ar rcsD failed (exit status: 1)`. Select the installed llvm-ar in
  the scratch bin directory.
* The first joined fit proof approved 56/75 sites. One diagnostic was
  `cannot prove at <= 4294967278 from cutpoint facts`. Additional
  upper bounds yielded 75/75, then 81/81 with the composed builder.
* The initial stock test every_test_file_is_registered failed twice,
  each with 414 passed, 1 failed, 5 ignored. First it reported
  `Bun 1.4.2 is older than the pinned Bun 1.4.5`, then
  `build the development programs together with cargo test -p exact-game-render-core --tests to list steady_alloc`.
  With Bun 1.4.5 and siblings built together, 415 suite tests, 51 core
  unit tests and nine 2D unit tests passed before adapter testing.
* The first workspace copy failed with
  `failed to load manifest for dependency exact-apple-world` and
  `No such file or directory (os error 2)` for apple/world/Cargo.toml.
  Include the Apple and Android workspace paths. The first binding
  lookup gave `error[E0463]: can't find crate for rc_ffi_5a2acd59dfc2328c`.
  Use the direct library search path for the generated binding.
* The first full overlay reported
  `ENOENT: no such file or directory, open '…/overlay/package.json'`.
  The suite passed 414, failed one and ignored five. A concurrent
  benchmark also replaced a binding of the same name. Doc tests hit
  `error[E0463]: can't find crate for exact_game_render_core` and
  `error[E0460]: found possibly newer version of crate rc_ffi_5a2acd59dfc2328c`.
  Six core doc tests failed and seven passed. Copy package.json and
  include the work directory in the binding identity. The full reruns
  passed without changing the test cases.


## Storage attempts

* The initial K sorter used elif and failed with
  `use an explicit return, binding or assignment`. Use else if.
* The first storage replay hit `[LSR0010] mixing operator precedence classes requires explicit parentheses`.
  Parenthesizing the packed-word shifts fixed it.
* The first Wasm test harness failed with
  `error: wasm32 Lean certify gate failed (151/238 sites Lean-certified)`.
  A second attempt reported 169/239. Separating updates from snapshot
  comparison passed the full gate and the resulting Wasm ran in Node.
* An adjacency mutation survived the initial check with 5/5 passing.
  Added touching intervals to both ends in the stock Rust oracle.
  The expanded trace refuses that change and all 32 others.

* Selecting the first available rlib for an order fixture produced
  error[E0463], can't find crate for exact_game_core. Use Cargo's
  artifact paths from the same offline build.
* The span upper-bound mutation survived 67 queries. The expanded
  83-query suite catches it. A rewrite after the final chunk was
  rejected by the initial edit checker. Allow the directory end.
* The first profile with the complete join failed with
  FileNotFoundError for imports.json. Run the import probe first.
* The first allocation comparison raised AssertionError, native
  storage trace mismatch. First run search count was six instead of
  two. Start the run counter at activation and retain previous
  single-slot statistics separately. The rerun matched all 8,192
  decisions. A targeted mutation script saw page_insert twice across
  production and oracle. The selector now includes the branch ending.
