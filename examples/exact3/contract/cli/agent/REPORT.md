# Contract CLI agent group

The two assigned implementations are complete for the frozen CLI v1
loans. K owns staging, typed extraction, lookup, commit and retry state,
face decoding and hashing, routes, schemas, projections and the final
web tree. Rust lends initialized storage, transports declared fields and
retries with larger buffers. The shipping Rust sources and tests stay
unchanged. This work is experimental.

## Ownership check on compiler 3214567e

Both source rows were already complete. The remaining row is a
replayed Rust test. There were no partial, adapter or untouched rows
to promote. The earlier shared-tool changes remain in K. No Rust
logic moved in this pass.

The pre-edit group comparison ran the full driver on commit 1533982b42.
A scratch runner supplied the historical mutation verifier because
the new kmutate executable changed the previous cache key. It checked
each archived result, compiler pin, table, test and source against
the previous run. All other phases ran normally. See evidence.json
and scratch/steer2-baseline.log.

After that run I capped the initial face and manifest digest buffer
estimates at the binding maximum. Input offsets still require an exact
conversion. The focused run passed 10 allocation arithmetic checks,
five bitwise comparisons of finite JSON numbers and three conversions
of nonfinite numbers to null. It matched 175 projection and web rows
and 30 manifests, ran 1,000 generated faces and 1,000 manifests, and
detected all 37 controls again. See focused.json. Per the fleet load
guidance the full suite ran before the edits. I used focused checks
afterward. No coverage row changed.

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
  approved 581 sites and retained 762 runtime checks.
- The linked oracle matched 302 rows plus 21 web tuples. Native O3,
  ASan/UBSan, Pilot and Wasm each passed 339 tests. Four seeded runs compared one
  million inputs each for faces, the reader, effects and manifests.
- All 22 bypass and transaction controls and 15 post-call substitutions were detected.
  The 12 mutation samples rejected 455 of 475 changes with no timeouts.
  The other 20 have individual equivalence arguments in
  mutation-survivors.tsv. All 12 samples were retained. The new
  runner checked their full tables and rejected seven changes to
  cached inputs or results. Both commands intended for future sweeps
  passed on unchanged values and agent_manifest fixtures.
- All three original agent cases and all 19 exact-agent-mcp tests
  passed in both the stock and adapter runs.

## Integration

The full group comparison exited 0. No additional failures appeared
and replaying the logs rejected eight negative controls. The comparison
checks for regression. Rung 3 also requires a passing suite.

Both Cargo commands exited 101. The primary driver reported missing
integration tests in reference_suite and adapter_suite. The it binary
aborted before both unsaved cases. Its output ended with

    fatal runtime error: stack overflow, aborting
    error: test failed, to rerun pass `-p contract --test it`

The Cargo summaries exclude this entire binary. The other Contract
targets reported 456 passed, nine failed and one ignored on each side.
The five affected targets were compile_cost, llp1248_wave1, pages,
ported and vnext. The stock notes compile took 34,870,484 instructions
at best against the 33,762,858 ceiling. The adapter took 35,775,544.
Other failures include format_slate, changed wire images and omitted
records, unsupported styles and formatting differences.

The group driver ran a supplemental check after
the two Cargo failures. It executes every depth test individually
and all the other cases together. It preserves Rust's explicit 2 MiB
stack and every ignore setting. The comparison requires every listed
test, including the ones with Rust's “should panic” suffix. The
full driver log is in scratch/steer2-baseline.log and the individual suite
logs are in scratch/target/contract-check.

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
face digest improved by 25.6%. The apparent 14.8% build improvement
was within the Rust control's 19.5% variation. Web projection slowed
by 18.3%. The integrated median was 6.0% faster with a 95% interval
from 24.2% faster to 11.1% slower. Median integrated process peaks
were 9.48 MiB for Rust and 9.81 MiB for K. See research.md and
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
in 60.06 seconds. Per the compiler team's fallback, all four commands ran
separately and exited 0. The seven budgets passed, all 22 caps tests
passed, issue format passed, and ref-check reported 337 LLP documents,
2,371 references in 66,369 files, zero errors and zero unchecked.
