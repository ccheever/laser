# Contract CLI publish lane

The K implementation of surface.rs is complete at rung 2. Publication
and reach remain partial at rung 2. Neither integration file has a K
compiler replay. The full check exits 1 because stock and adapted
Contract both fail. No rung 3 or 4 credit is claimed.

| Rung | Files | Physical Rust lines |
| --- | ---: | ---: |
| 0, compiler inputs captured only | 2 | 250 |
| 1 | 0 | 0 |
| 2, one complete and two partial | 3 | 1,000 |
| 3 and 4 | 0 | 0 |
| Total | 5 | 1,250 |

Coverage uses the physical-line convention now supported by the lead's
inventory check. The aggregate inventory includes five final empty lines.

## Checks

* The run used K 91ed8193, its matching Lean checker and Rust 1.100.1
  at Exact3 fa6a2bcc. It follows a first run on 9d7587d8 and a new
  compiler rollout during this task. See [evidence.json](evidence.json).
* All 290 cases passed on optimized native, ASan/UBSan, Pilot and
  Node Wasm. They include 259 Rust observations and 31 protocol tests.
  Lean approved 1,347 of 2,003 native sites and 2,508 of 3,194 Wasm
  sites. The remaining 656 and 686 sites retain runtime checks.
* Fifteen million generated operation comparisons matched. The manifest
  sequence comparison uses a Rust model with successful callbacks.
  The typed journal comparison checks acceptance and decoded fields.
  Rust still supplies typed rejection text.
* All 33 skipped bindings and all eight handwritten early returns failed
  their probes. Reversing the timestamp comparison broke 28 tests.
* The rerun refused 197 of 200 mutations with no timeouts. The three
  [equivalent survivors](mutation-survivors.tsv) affect two unreachable
  comparison boundaries and the fixed SHA-256 result length.
* The adapter passed 16 focused tests. The additional K tool signature
  and digest join passed 19. Both included the six tests in scope.
* Stock and adapted Cargo runs each passed 2,275 Contract tests, failed
  the same 116 and ignored two. Both overflowed the stack in
  stack_depth::deep_whens_fit_a_small_stack and passed 19 of 19
  exact-agent-mcp tests. Both full commands exited 101. The failed
  targets were compile_cost, it, llp1248_wave1, pages, ported and vnext.
  The [study](research.md) records failure output and resume handling.
* The repository gate passed all 22 regression tests and checked 2,028
  LLP references with zero errors. Nine paired one-million-comparison
  samples had medians of 35.913 ms for Rust and 8.185 ms for K. Combined
  peak RSS was 2 MiB. This benchmark excludes filesystem work.

## Blockers

* Publication needs exact typed journal diagnostics in K. Rust also
  retains descriptor operations and portions of recovery traversal.
* Reach needs the compiler's declared-manifest callbacks. The Rust
  shim still projects tool rows, invokes auth and native hatches, and
  commits Plan updates.
* Surface has K implementations for both readers, directory traversal
  and Plan analysis. The full-suite failure prevents rung 3.
* Launch identity needs cli_compile_warned and lowering. Plan surface
  needs the driver through GUI and terminal compilation and the command
  path. All 30 compiler inputs remain separate from the K replays.

The integration branch had yet to receive the installed compiler's
sources at the final fetch. The checkout comparison against 91ed8193
still differs in 43 compiler files. The lane left the compiler untouched.

[BLOCKERS.md](BLOCKERS.md) gives affected line ranges and minimal probes.
Run ./check.sh for the full comparison and ./check.sh bench for timing
from examples/exact3/contract/cli/publish. Logs are under
scratch/target/cli-publish in the lane.
