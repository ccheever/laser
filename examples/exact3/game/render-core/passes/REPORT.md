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
This uses physical lines at the pin. The prior combined run covered
a different implementation and cannot certify this revision.

## What changed

K now builds and compares batches, publishes checked draw rows, plans
depth clears and tiled passes, stably orders non-spatial blended draws,
maintains the view grid table, emits clear bytes and decides which post
targets retire. It uses the shared pass contract and base 007 merge.
The Rust adapter still owns live caller objects and backing allocations.

## Verification

* Standalone native archive and 26,691-byte Wasm module built with a
  nonexistent Rust tree. Lean verified 79 functions per target with
  204 of 293 sites approved and 89 residual. The combined join had
  2,299 of 3,113 sites approved and 814 residual per target.
* 1,835 Rust vectors matched. All 32 tests passed on optimized native,
  checked sanitizer, Pilot and Wasm. All 35 hand-seeded faults failed.
  The deterministic sample rejected 199 of 200 mutations, with the
  single equivalent assignment explained in mutation-survivors.tsv.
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

The selected integration traces covered 27 passes exports. Direct
Rust probes exercised five more. Suppressing each call independently
failed its control in all 32 cases. The direct-only witnesses cover
rc_batch_draws, rc_batch_equal, rc_blend_holds, rc_lit_message and
rc_post_present. These probes supplement the unmodified suites.

The repository's `npm run check` passed all 22 cap regression tests,
issue formatting and LLP validation. `git diff --check` passed.

## Remaining work

* batch.rs needs the registered producer, geometry reach and Store
  loans for draw filtering, counted draws and live span and clip runs.
* phases.rs needs producer fit and draw completions, spatial owner
  comparisons, frame caches and typed camera and device loans.
* pixel.rs needs the live seat and frame writer, uniform callback,
  GPU command stream and resource handles.
* post.rs needs the guarded presentation, schedule callbacks and
  device retirement. Public runtime callbacks fail with LSR0105.
  NOTES.md describes the requests to the owners.
* The shared manifest reports `AssertionError: game/render-core/src/faults.rs`.
  The lead's inventory counts a terminal empty row. This group checks
  the nine paths and physical lengths against the pin, then runs the
  common production join in the specified order. The aggregate ledger
  remains with the lead.
* The workspace Bun is missing. Both Cargo runs fail at
  `tests/suite/registered.rs:12` in `every_test_file_is_registered`.

```text
run the registration check with the workspace's Bun: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

Run `./check.sh` with the pinned Bun available before promoting any
row. Repeat the direct probes when the lead incorporates the shared
contract. Keep the four sources partial until the owner loans land.
