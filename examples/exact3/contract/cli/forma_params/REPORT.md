# Forma parameters lane

The nine assigned files total 5,659 Rust lines. This is a partial port
with no rung 3 claim. The branch is lane/contract-cli-g-forma_params.

| Highest rung | Files | Assigned lines | Status |
|---|---:|---:|---|
| 0 | 5 | 2,916 | Each test module has some cases outside the K paths |
| 1 | 0 | 0 | |
| 2 | 4 | 2,743 | 3 partial source files (2,058) and one replayed test file (685) |
| 3 | 0 | 0 | Integration blocked |

The line totals measure files, including Rust portions of partial files.
The K implementation is 1,235 lines across twelve files. The group README
lists the interface, remaining responsibilities and scaffolding. NOTES.md
lists the missing provider operations. No shared declaration change is
requested.

## Checks

* npm run check passed all 22 regression checks, budgets, issue formatting
  and reference validation.
* 1,413 Rust observations. All 81 tests passed on each of optimized
  native, native with address and undefined-behavior sanitizers, Pilot
  and Wasm. The three-arm replay also passed without a Rust tree.
* Lean approved 858/1,557 sites in the native library, leaving 699
  residual, and 1,684/2,513 on the Wasm replay build, leaving 829.
* 473/480 sampled K mutations rejected, zero final timeouts. Seven
  equivalent changes are in mutation-survivors.tsv. The harness verifies
  all twelve cached sweeps before integration.
* The 73 assigned integration cases passed unchanged on both builds.
  Per-case tracing recorded K entry in 47. Only forma_levels ran all
  its cases through K. The five other test rows stay at rung 0.
* Both builds passed all 19 exact-agent-mcp tests. Contract stock had
  2,274 passes and 117 failures. Adapted had 2,273 passes and 118
  failures. Both had two ignored tests and the same stack abort. The
  counts include the recovery runs for cases lost in the abort.
* Both Cargo commands exited 101. The default check.sh comparison
  exited 1. The only added failure was compile_cost, with 34,707,512
  instructions against a ceiling of 33,762,858 for apps/notes. Three
  isolated repeats on the final binary failed without a traced K call.
  Stock passed that gate in both comparisons. The cause remains open.
* On 504,500 pairs of lexical probes the median of seven optimized runs
  was 21.862 ms for K and 15.054 ms for Rust. Median peak process RSS
  was 1,966,080 bytes for both. No end-to-end speed claim is made.

## Blockers and next work

Graph currently provides no K source loader. Locations lacks an end-to-end
mapped plan with element, binding, state and source revision data. Syntax,
lowering, checked Forma generations, edit application, compiler and tools
still own parts of the requested paths. The group uses completion inputs
and typed loans for the implemented algorithms. Replace those stand-ins
when the producers can supply the full lease, then rerun all nine rows.
The failed Contract baseline, the stack overflow and the adapter-only
cost failure also block integrated acceptance. See BLOCKERS.md for output
and research.md for details. The group keeps the complete named failure
sets, calls by case and command evidence in oracle/integration.json and
evidence.json. No reviewer or remote service was used.
