# Contract CLI publish group

No row advanced to complete. The three source files have partial rung 2
implementations. The publication row now uses the shared K artifact,
slot and transaction records. Reach now edits the shared K Plan. The two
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
  RUST_TREE and EXACT3_BASE unset for all four archives. The combined
  JSON replay reported five complete files, 327 passes and no entry
  errors or fuel exhaustion.
* All 327 cases passed on optimized native, ASan/UBSan, Pilot and
  Node Wasm. The main 303 include 265 Rust observations. Separate
  files cover two surface boundaries, ten shared-record tests, six
  publication tests and six Plan edits, including four complete Rust
  image comparisons. Lean approved the following sites. All remaining
  sites keep their runtime checks.

  | Build | Native | Wasm replay |
  | --- | ---: | ---: |
  | Main | 1,381/2,047 | 2,711/3,410 |
  | Surface boundary replay | Same library | 1,393/2,059 |
  | Shared records | 110/156 | 285/333 |
  | Publication store | 117/166 | 248/305 |
  | Plan editor | 1,299/1,793 | 1,334/1,828 |

* Seventeen million generated operation comparisons matched. The
  manifest comparison models successful callbacks. The typed journal
  comparison checks acceptance and decoded fields. Two further checks
  cover sorted lock insertion and first matching tool.
* All 35 skipped binding calls were refused. Reversing timestamp order
  broke 29 tests. The column and Cargo suffix controls both failed
  their named tests.
* The repository gate passed in 26.97 seconds, including budgets,
  22 regression tests, issue format and 2,371 LLP references with
  zero errors.
* Nine paired million-comparison
  samples had medians of 32.282 ms for Rust and 9.492 ms for K.
  Combined peak RSS was 2,129,920 bytes. This measures the newest-source
  comparator and excludes the directory traversal.
* All five requested sweeps ran on 3214567e. Four refused 40/40.
  Surface refused 37/40 after the new vectors. The two unchanged
  shared-record and store campaigns retained 39/40 and 40/40 on the
  same pin. The new Plan editor refused 39/40. Together the eight
  campaigns refused 315 of 320, with no timeouts.
  [The table](mutation-survivors.tsv) explains the survivors.
  All 20 skip and ID faults were detected along with eight early
  returns, two pre-call reader replacements and eight Rust answers
  substituted after a successful K call.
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

* K now owns journal admission, metadata, slot selection and lease
  transfer, completion sequencing and recovery status. Publication
  still uses a discarding serde visitor for typed parse errors. Rust
  checks journal headers, marker metadata and required identities.
  K must reconstruct its private tables between calls because native
  owners cannot import the executable shared modules at this pin.
* Reach retains Rust auth and native hatch callbacks, projection of
  compiler objects, Plan conversion and final app ID assignment.
  K edits hatch, module and tool rows, resolves source
  locations and emits manifest refusals through the shared batch.
* Surface has a Rust path for declarations and Plans beyond the K
  transport limit. The separate TypeScript producer is in map.rs.
  A scratch comparison exercised its map lease, omission and
  committed declaration fields. See [NOTES.md](NOTES.md).
  A real 4 GiB read-only mapping reproduced the binding's length trap
  and verified the adapter's diagnostic and empty key map.
* Launch identity requires cli_compile_warned and lowering. Plan surface
  requires GUI and terminal compilation and command dispatch. All 30
  captured compiler inputs remain separate from the K replay count.

See [the probes](BLOCKERS.md) and [the study](research.md). Run
`./check.sh` for the differential comparison, `./check.sh --strict` for
the full green integration requirement and `./check.sh bench` for timing.
