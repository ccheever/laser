# Contract CLI publish group

The three source files have partial rung 2 implementations. The two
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

* The comparison used compiler 335a4d45, its matching Lean checker and
  Rust 1.100.1 at Exact3 fa6a2bcc. The merged crates match the compiler
  pin. The standalone K check and native archive build passed with
  RUST_TREE and EXACT3_BASE unset.
* All 301 cases passed on optimized native, ASan/UBSan, Pilot and
  Node Wasm. These include 265 Rust observations and 36 protocol tests.
  Lean approved 1,373 of 2,036 native sites and 2,687 of 3,383 Wasm
  sites. The remaining 663 and 696 sites retain runtime checks.
* Seventeen million generated operation comparisons matched. The
  manifest comparison models successful callbacks. The typed journal
  comparison checks acceptance and decoded fields. The two new
  comparisons check sorted lock insertion and first matching tool.
* All 35 skipped binding calls were refused. Reversing timestamp order
  broke 28 tests. The column mutation failed the new multiline vector.
* The repository check passed 22 regression tests and checked 2,169
  LLP references with zero errors. Nine paired million-comparison
  samples had medians of 28.871 ms for Rust and 8.246 ms for K.
  Combined peak RSS was 2 MiB. This measures the newest-source
  comparator and excludes the directory traversal.
* The five mutation runs rejected 195 of 200 changes. The five
  [equivalent survivors](mutation-survivors.tsv) were all in surface.
  None timed out. All eight handwritten early returns and both
  Rust-reader substitutions were detected.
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
  descriptor operations and slot traversal. K now inserts lock rows.
* Reach retains Rust auth and native hatch callbacks, projection of
  compiler objects and Plan changes. K now searches tool names.
* Surface has a Rust path for declarations and Plans beyond the K
  transport limit. The row has been lowered to partial. A real 4 GiB
  read-only mapping reproduced the binding's length trap and verified
  the adapter's diagnostic and empty key map.
* Launch identity requires cli_compile_warned and lowering. Plan surface
  requires GUI and terminal compilation and command dispatch. All 30
  captured compiler inputs remain separate from the K replay count.

See [the probes](BLOCKERS.md) and [the study](research.md). Run
`./check.sh` for the differential comparison, `./check.sh --strict` for
the full green integration requirement and `./check.sh bench` for timing.
