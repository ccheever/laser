# Contract CLI agent group

The two assigned implementations are complete for the frozen CLI v1
loans. K owns staging, typed extraction, lookup, commit and retry state,
face decoding and hashing, routes, schemas, projections and the final
web tree. Rust lends initialized storage, transports declared fields and
retries with larger buffers. The shipping Rust sources and tests stay
unchanged. This work is experimental.

## Audit follow-up on compiler 3214567e

The audit confirmed all three rung-2 rows. Two new addNote vectors
now reject the digest mutation the reviewer found. A test that
changes the same guard in a scratch copy failed exactly those two
cases on both native builds and Pilot. The unmodified writer passed.

Both normal manifest commands now check K's transaction and answer
on every input. The million-input run saw 749,906 K digests and
250,094 K refusals. All 1,040 in-process byte changes reached the
caller. The vector run checked all 32 cases both ways. The two
commands both rejected a probe-aware bypass and a Rust substitution
after K had returned.

The boundary step covered ten allocation checks, five finite bit
patterns and three nonfinite conversions to null. It also exercised
25 forced splits in the five JSON record writers and an 8,388,612-byte
field on the production path. See AUDIT-RESPONSE.md for how to replay
each finding and which larger inputs remain outside this evidence.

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
records and counts are in evidence.json. A read-only archive with
a fresh work directory ran ./check.sh --group using CLI_AGENT_EVIDENCE.
That run verified all 12 archived records with no scratch results and
wrote scratch/audit-replay.json. The K-only build produced all 12
static libraries and binding files with RUST_TREE and EXACT3_BASE unset.

- All 12 modules built and verified with Lean. The individual checks
  approved 581 sites and retained 762 runtime checks.
- The linked oracle matched 329 rows plus 23 web tuples. Native O3,
  ASan/UBSan, Pilot and Wasm each passed 368 tests. Four seeded runs
  compared one million inputs each for faces, the reader, effects and
  manifests.
- The check detected the original 22 bypass and transaction controls,
  15 post-call substitutions, four new manifest faults and M5.
- The fixed Wasm stage rejected 455 of 475 sampled changes.
  No fault timed out.
  The other 20 have individual equivalence arguments in
  mutation-survivors.tsv. All five transcript families changed. New
  samples use the fixed Wasm stage first and run the remaining arms
  on each survivor. Reuse checks the complete staged inputs, kmutate
  executable, command and table digest. The original three records
  with changed imports are superseded. The archived verifier rejected
  286 individual changes to the live inputs across the 12 modules,
  plus altered metadata and tables. Both force switches worked.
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
ported and vnext. The stock notes compile took 34,019,358 instructions
at best against the 33,762,858 ceiling. The adapter took 34,498,865.
Other failures include format_slate, changed wire images and omitted
records, unsupported styles and formatting differences.

The group driver followed both Cargo failures with a supplemental
check. It executes every depth test individually
and all the other cases together. It preserves Rust's explicit 2 MiB
stack and every ignore setting. The comparison requires every listed
test, including the ones with Rust's “should panic” suffix. The
full driver log is in scratch/audit-check.log and the individual suite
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

Keep shipping Rust. Across 21 alternating pairs per workload, K
reduced face digest time by 23.5% and build time by 12.9%. Web
projection took 23.0% longer. The integrated median was 4.8% faster
with a 95% bootstrap interval of 3.1% to 7.4% faster. The 13.6%
Rust control variation leaves that improvement unresolved. Median
integrated process peaks were 9.58 MiB for Rust and 9.73 MiB for K.
See research.md and benchmark.json. Profile web conversion and digest
traversal in the separate integrated pass.

The five JSON record writers page string and key bytes. Plan tables,
readers, selectors and canonical digests still use contiguous u32
loans. Larger trees need the segmented interface in NOTES.md. Lean replay helper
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
2,475 references in 74,410 files, zero errors and zero unchecked.
