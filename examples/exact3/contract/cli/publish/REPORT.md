# Contract CLI publish group

No row advanced to complete. The three source files have partial rung 2
implementations using the shared K diagnostics and source tables. The two
integration test files have captured Rust inputs. The owning groups
have yet to supply their K compiler and command entry points.
[Audit response](AUDIT-RESPONSE.md) explains each change and control.

| Rung | Files | Physical Rust lines |
| --- | ---: | ---: |
| 0, compiler inputs captured only | 2 | 250 |
| 1 | 0 | 0 |
| 2, partial | 3 | 1,000 |
| 3 and 4 | 0 | 0 |
| Total | 5 | 1,250 |

## Verification

* The comparison used compiler 3214567e, its matching Lean checker and
  Rust 1.100.1 at Exact3 fa6a2bcc. The merged crates match the compiler
  pin. The standalone K check and native archive build passed with
  RUST_TREE and EXACT3_BASE unset.
* All 311 cases passed on optimized native, ASan/UBSan, Pilot and
  Node Wasm. These include 265 Rust observations and 46 protocol tests.
  The compiler's combined JSON report marked both files complete.
  Lean approved 1,376 of 2,036 native sites and 2,690 of 3,383 Wasm
  sites in the original build. The shared build had 110 of 156 native
  and 285 of 333 Wasm sites approved. The rest retain runtime checks.
* Seventeen million generated operation comparisons matched. The
  manifest comparison models successful callbacks. The typed journal
  comparison checks acceptance and decoded fields. The two new
  comparisons check sorted lock insertion and first matching tool.
* All 35 skipped binding calls were refused. Reversing timestamp order
  broke 28 tests. The column mutation failed the new multiline vector.
* The combined repository gate timed out after 60 seconds. Each part
  passed separately, including budgets, 22 regression tests, issue
  format and 2,288 LLP references with zero errors.
* Nine paired million-comparison
  samples had medians of 59.809 ms for Rust and 17.969 ms for K.
  Combined peak RSS was 2 MiB. This measures the newest-source
  comparator and excludes the directory traversal.
* The new sweep rejected 39 of 40 changes. Its sole survivor toggles
  an unused flag in a private map. The unchanged five runs retain 195
  of 200 refusals on compiler 335a4d45. The [equivalence table](mutation-survivors.tsv)
  explains all six survivors. None timed out. All 12 new skip and ID
  replacement controls were detected, along with eight handwritten
  early returns and both Rust-reader substitutions.
* The focused recovery suite passed 16 tests and the join with K agent
  faces passed 19. Both included all six assigned tests. The separate
  observation confirmed K execution for all eight public functions.
* The differential check exited 0. Stock and adapted Cargo both exited
  101 with identical named outcomes. Each passed 2,275 Contract tests,
  failed 116, ignored two and aborted in
  `stack_depth::deep_whens_fit_a_small_stack`. Both passed all 19
  exact-agent-mcp tests. Full integration remains red, so there is
  no rung 3 credit. [Evidence](evidence.json) retains the raw results.

## Blockers

* Publication still uses serde's typed Artifact errors and Rust
  descriptor operations and slot traversal. K selects the failed
  file and produces the diagnostic after any recovery attempt.
* Reach retains Rust auth and native hatch callbacks, projection of
  compiler objects and Plan changes. K now resolves source
  locations and emits manifest refusals through the shared batch.
* Surface has a Rust path for declarations and Plans beyond the K
  transport limit. The separate TypeScript producer is in map.rs. A scratch comparison exercised its map lease,
  omission and committed declaration fields. See [NOTES.md](NOTES.md).
  A real 4 GiB read-only mapping reproduced the binding's length trap and verified
  the adapter's diagnostic and empty key map.
* Launch identity requires cli_compile_warned and lowering. Plan surface
  requires GUI and terminal compilation and command dispatch. All 30
  captured compiler inputs remain separate from the K replay count.

See [the probes](BLOCKERS.md) and [the study](research.md). Run
`./check.sh` for the differential comparison, `./check.sh --strict` for
the full green integration requirement and `./check.sh bench` for timing.
