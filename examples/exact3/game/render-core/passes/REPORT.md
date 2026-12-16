# Render-core passes lane

All nine assigned files are accounted for at rung 2. Rung 3 remains
blocked. Keep the shipping Rust implementation.

| Highest rung | Source files | Test files | Rust lines |
|---|---:|---:|---:|
| 0 | 0 | 0 | 0 |
| 1 | 0 | 0 | 0 |
| 2 | 5 | 4 | 4,719 |
| 3 | 0 | 0 | 0 |
| 4 | 0 | 0 | 0 |

Lighting is complete (80 lines). Batch, phases, pixel and post are
partial (1,948 lines). Four test files are replayed (2,691 lines).
All counts use the physical
lines specified in the brief.

## What changed

| Source | Work moved to K | Remaining owner dependency |
|---|---|---|
| phases.rs | Validate the registered slot before fit, publish checked plan windows and order draws. Retain revision and motion descriptors. | Producer fit and draw results, spatial owner comparison, live order cache, cameras and target views. |
| pixel.rs | Reserve the writer prefixes, charge uploads, fill bytes, select clear pipelines and uniform routes. | Synchronized seat, UniformWrite, actual device commands, handles and epoch loan. |
| batch.rs | Validate renderer and owner, pipeline and geometry indices, layout runs, optional range and signed reach. | Store spans, clips, geometry cache, filter and counted draw callbacks. |
| post.rs | Resolve registration and hook actions, compare target names, select variants, validate phase and decide retirement. | Producer scene and schedule results, presentation unwind guard and release of named targets. |

The group imports the lead's declarations directly. See NOTES.md under
“For the lead” for each missing interface. Each callback reproducer in
repro/ fails with LSR0105 on compiler 3214567e. The public
boundary needs runtime producer requests and completions.

## Verification

* With a nonexistent Rust tree, the release build produced a native
  archive and a 32,362-byte Wasm module. Lean verified 102 functions
  per target with 267 of 394 sites approved and 127 residual. The full
  join had 2,428 of 3,290 sites approved and 862 residual per target.
* The default check matched 1,835 Rust vectors and ran 47 K tests per
  configuration on optimized native, native with sanitizers, Pilot and
  Wasm. The generated native run compared one million inputs each for
  depth, deferred cache matches, phase partitioning, clear and upload
  decisions, batch admission and post schedules.
* All 35 hand-seeded faults were rejected. The recorded sweeps rejected
  413 of 417 sampled changes across eleven implementation files. Four
  equivalent changes are explained in mutation-survivors.tsv and
  oracle/cases/mutation-survivors.tsv. Unchanged inputs reused checked
  receipts. The shared contract suite separately passed nine tests per
  configuration.
* In 21 paired samples of 262,144 depth keys, K took 16.44% longer
  than shipping Rust and 2.09% less time than flat checked Rust.
  The timed loop allocates nothing. Inputs take 64 bytes per matrix
  and 24 per pair. See research.md and paired.csv for intervals,
  scratch storage and the limits of this measurement.

## Integration attempt

The default check completed the stock comparison. Both Cargo commands
exited 101 with the same single failure and matching results across 38
programs. The check records this outcome in `integration_attempt`.

| Package on each run | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-game-render-core | 499 | 1 | 8 |
| exact-game-2d | 236 | 0 | 2 |

Each log contained 140 GPU adapter openings and no NOT RUN marker.
One additional cinematic post test passed on the joined adapter.
All 48 assigned cases passed and entered K. The 23 passes cases,
15 attachment cases, two depth cases and five of eight round3 cases
used passes functions. The other three round3 cases exercised frame
and device functions for conflicting targets and repeated multisampling.

The integration traces entered 41 passes exports. Direct Rust
probes covered the other 11. Suppressing each call failed its
positive witness. A second, direct control changed each successful
native answer and rejected substitution of the original answer on
all 52 exports. Direct probes establish the ABI behavior only.
The individual witnesses are in evidence.json.

The repository's `npm run check` and `git diff --check` passed.

## Integration blockers

The shared source list still needs contracts/passes.lsrk,
contracts/writer.lsrk and contracts/reach.lsrk. The group runner resolves
them in scratch before the common join. The aggregate manifest reports
`AssertionError: game/render-core/src/faults.rs` because the lead's
inventory includes a terminal empty row. This runner validates all nine
physical counts against the pin. Only the lead can update the aggregate.

Both Cargo runs failed at `tests/suite/registered.rs:12` in
`every_test_file_is_registered`. The workspace requires Bun 1.4.5.

```text
run the registration check with the workspace's Bun: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

Repeat the full check with the pinned Bun and the owner interfaces
before promoting the affected rows.
