# Contract CLI agent group

The two assigned implementations are complete for the frozen CLI v1
loans. K owns staging, typed extraction, lookup, commit and retry state,
face decoding and hashing, routes, schemas, projections and the final
web tree. Rust lends initialized storage, transports declared fields and
retries with larger buffers. The shipping Rust sources and tests stay
unchanged. This work is experimental.

## Coverage by highest verified rung

| Rung | Files | Rust lines |
|---|---:|---:|
| 1 only | 0 | 0 |
| 2 | 3 | 1,213 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

The source rows are agent_manifest.rs (848) and faces.rs (85).
The replayed test row is tests/it/agent_manifest.rs (280). The totals
use the brief's physical lines. No scaffolding counts toward coverage.

## Checks

The group lives in laser/examples/exact3/contract/cli/agent. From a
lane shell with lane-env.sh sourced, run ./check.sh there for the
comparison and ./check.sh bench for the baseline. The pinned compiler
is 3214567e. Exact3 is fa6a2bcc, built with rustc 1.100.1. The command
records and counts are in evidence.json.

- All 12 modules built and verified with Lean. The individual checks
  approved 577 sites and retained 762 runtime checks.
- The linked oracle matched 302 rows. Each of native O3, ASan/UBSan,
  Pilot and Wasm passed 317 tests. Four seeded runs compared one
  million inputs each for faces, the reader, effects and manifests.
- All 17 bypasses and 15 post-call substitutions were detected.
  The 12 mutation samples rejected 454 of 475 changes with no timeouts.
  The other 21 have individual equivalence arguments in
  mutation-survivors.tsv. The full comparison reused verified samples
  from the same compiler, source closure, runner and vectors.
- All three original agent cases and all 19 exact-agent-mcp tests
  passed in both the stock and adapter runs.

## Integration

Both Cargo commands exited 101. The primary driver reported missing
integration tests in reference_suite and adapter_suite. The it binary
aborted before both unsaved cases. Its output ended with

    fatal runtime error: stack overflow, aborting
    error: test failed, to rerun pass `-p contract --test it`

The Cargo summaries exclude this entire binary. The other Contract
targets reported 456 passed, nine failed and one ignored on each side.
The five affected targets were compile_cost, llp1248_wave1, pages,
ported and vnext. The stock notes compile took 34,627,031 instructions
at best against the 33,762,858 ceiling. The adapter took 35,161,789.
Other failures include format_slate, changed wire images and omitted
records, unsupported styles and formatting differences.

The supplemental check runs the unmodified depth tests individually
and all remaining cases together. It preserves the explicit 2 MiB stack
and every ignore setting. The first result parser rejected the Rust
“should panic” suffix. The revised parser includes that failed case
and requires exact agreement with the list of tests. The original
driver output remains in scratch/check.log. The detailed suite logs
are under scratch/target/contract-check.

The comparison was run in stages. The primary ./check.sh exited 1.
After adding recovery, I ran the supplemental comparison against the
original suite outputs and both test binaries. It exited 0. The final
comparison also reproduced these results from the saved logs and
rejected eight negative controls. I did not repeat the whole build
after wiring the supplemental step into the group driver.

| Suite | Passed | Failed | Ignored | Aborted |
|---|---:|---:|---:|---:|
| Recovered it, each build | 1,819 | 107 | 1 | 1 |
| All Contract, stock | 2,275 | 116 | 2 | 1 |
| All Contract, adapter | 2,275 | 116 | 2 | 1 |
| exact-agent-mcp, each build | 19 | 0 | 0 | 0 |

The recovered tests include both unsaved cases. All 1,928 names and
outcomes matched. The aborting case on both sides was
stack_depth::deep_whens_fit_a_small_stack. No failure was added.
The stock failures and abort block rung 3. The lead can rerun the
comparison after the pinned baseline passes.

## Limits and decision

Keep shipping Rust. Across 21 alternating pairs per workload, the
face digest improved by 27.7%. The apparent 15.6% build improvement
was within the Rust control's 16.0% variation. Web projection slowed
by 21.3%. The integrated median was 7.3% slower with a 95% interval
from 4.2% faster to 54.2% slower. Median integrated process peaks
were 9.50 MiB for Rust and 9.81 MiB for K. See research.md and
benchmark.json. Profile web conversion and digest traversal in the
separate integrated pass.

Each v1 tree must fit u32 offsets in one loan. Larger trees need a
segmented interface as described in NOTES.md. Lean replay helper
loops and the Wasm arena stack restriction have local workarounds in
the harness. The lane root BLOCKERS.md records the reproducer.
The brief disallows reviewers and remote commands. The Astra 6.3,
Fable and Neon seats remain open.

## Repository checks

The final npm run check reported “LLP references and metadata: spawnSync
python3 ETIMEDOUT” and “Gate exceeded its 60-second budget.” It exited 1
in 60.01 seconds. Per the compiler team's fallback, all four commands ran
separately and exited 0. The seven budgets passed, all 22 caps tests
passed, issue format passed, and ref-check reported 337 LLP documents,
2,305 references in 60,873 files, zero errors and zero unchecked.
