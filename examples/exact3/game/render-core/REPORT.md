# Render core lead handoff

The lead assignment is complete for the schedule group. The whole
crate remains experimental and incomplete. Keep production Rust.

The schema was frozen in 5e03c9cd. PLAN.md landed in 55adc112 within
the first hour. The README maps public items. GROUPS.tsv lists every
Rust path once, with integration dependencies. The coordinator can
dispatch all groups except schedule. The last local integration base
was 4c2a6677. All work is on lane/game-render-core-lead.

## Coverage at the Exact3 pin

| Highest rung | Sources | Tests and fixtures | Files | Rust lines |
|---|---:|---:|---:|---:|
| 0 untouched | 51 | 74 | 125 | 40,639 |
| 1 | 0 | 0 | 0 | 0 |
| 2 | 0 | 0 | 0 | 0 |
| 3 complete or replayed | 2 | 1 | 3 | 777 |
| 4 | 0 | 0 | 0 | 0 |
| Total | 53 | 75 | 128 | 41,416 |

The two completed sources are schedule.rs (300) and depth_fit.rs (109).
The four cases in lit_scheduled.rs (368) ran through the adapter.
Rust still owns the rest of the renderer and frame lifecycle. No other
test files count as replayed. The schema and all 57 vendored files
match their frozen or provider versions. Scaffolding is excluded.

## Checks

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

* The other eleven groups have exclusive assignments. Their 125 rows
  await values, keys, storage, spatial, assets, records, producer,
  device, sync, passes and frame. Coverage identifies each pending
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
