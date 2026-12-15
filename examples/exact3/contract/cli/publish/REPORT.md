# Contract CLI publish lane

The five assigned paths are blocked below integration. Three source
files have partial K implementations. Neither Rust integration file can
claim K replay. See [BLOCKERS.md](BLOCKERS.md) for each remaining boundary.

| Rung | Files | Physical Rust lines | Lead inventory lines |
| --- | ---: | ---: | ---: |
| 0, captured compiler inputs only | 2 | 250 | 252 |
| 1 | 0 | 0 | 0 |
| 2, partial differential coverage | 3 | 1,000 | 1,003 |
| 3 and 4 | 0 | 0 | 0 |

The lead counts newlines plus one per file. The five files total 1,250
physical lines. No full source file or integration row is complete.

## Verification

* Native optimized, sanitizer, Pilot and Node Wasm each passed all 276
  cases. Those comprise 258 Rust vectors and 18 protocol tests. Native
  Lean approved 1,033 of 1,556 sites with 523 residual. Wasm approved
  1,757 of 2,305 with 548 residual.
* Nine million generated comparisons agreed. All 23 binding bypasses
  failed their probes. K tests refused 196 of 200 sampled mutations.
  Four equivalent survivors are documented in mutation-survivors.tsv.
* All 16 focused tests passed with the publish adapter. The separate K
  face join passed all 19 focused tests. Both runs included all six
  tests in the assigned files.
* Stock and publish-only Cargo runs each passed 2,275 Contract tests,
  failed 116 and ignored two. One additional test overflowed its stack.
  Both passed all 19 exact-agent-mcp tests. The two Contract failure
  lists and aborting case matched. Both full runs exited 101.
* The check stages were rerun separately after correcting the test-name
  parser and mutation tests. The recorded failures remain visible.
  The repository gate passed with 22 regression cases and zero errors
  among 1,980 LLP references.
* Nine paired samples of one million newest-source comparisons had
  medians of 41.010 ms for Rust and 9.158 ms for K. Combined peak RSS
  was 2 MiB. This workload excludes filesystem and compiler costs.

## Remaining work

The stock failures affect compile_cost, it, llp1248_wave1, pages, ported
and vnext. The aborting test is stack_depth::deep_whens_fit_a_small_stack.
Journal recovery, canonical locks, native map materialization, plan
projections and callbacks still use Rust. Driver, analysis and command
have no K entry points here for the 22 launch and eight plan or CLI
inputs. Rung 3 requires all of these boundaries to be resolved and a
green suite through a thin adapter.

The group directory is examples/exact3/contract/cli/publish in Laser.
Run ./check.sh for evidence and ./check.sh bench for the benchmark.
The check exits nonzero on the two full-suite failures. The raw logs
are in scratch/target/cli-publish under the lane root.
