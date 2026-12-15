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
* All 299 cases passed on optimized native, ASan/UBSan, Pilot and
  Node Wasm. These include 265 Rust observations and 34 protocol tests.
  Lean approved 1,373 of 2,036 native sites and 2,618 of 3,313 Wasm
  sites. The remaining 663 and 695 sites retain runtime checks.
* Seventeen million generated operation comparisons matched. The
  manifest comparison models successful callbacks. The typed journal
  comparison checks acceptance and decoded fields. The two new
  comparisons check sorted lock insertion and first matching tool.
* All 35 skipped binding calls were refused. Reversing timestamp order
  broke 28 tests. The column mutation failed the new multiline vector.
* The repository check passed 22 regression tests and checked 2,169
  LLP references with zero errors. Nine paired million-comparison
  samples had medians of 27.811 ms for Rust and 7.113 ms for K.
  Combined peak RSS was 2 MiB. This measures the newest-source
  comparator and excludes the directory traversal.
* The full Cargo and mutation comparisons are running.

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
