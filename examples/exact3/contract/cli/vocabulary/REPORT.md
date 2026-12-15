# Vocabulary group report

## Decision

Keep the shipping Rust implementation. The experimental K library
passes differential checks. Rung 3 is blocked by the unmodified
reference tests. No adoption or independent review is claimed.

| Highest rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 2 | 6 | 2,579 | Function roster and all vocabulary source files |
| 1 | 0 | 0 | |
| 0 | 3 | 2,315 | Partial replay of both vocabulary test files, docs.rs untouched |
| 3 or 4 | 0 | 0 | |
| Total | 9 | 4,894 | This group only |

The test rows stay at zero because some cases exercise compiler,
runner, docs, symbol or OS behavior outside this group. The two
vocabulary files contain 55 enabled tests on this Mac. docs.rs contains
six more. The Linux-only /dev/full case did not run. A failed assertion
can prevent later commands in the same test from running. The captured
307 invocations represent 278 distinct argument lists. We do not count
those as whole-file replay.

## Evidence

The latest machine-readable record is [evidence.json](evidence.json).
It records the Exact3 and Laser commits, host, Rust version, command
outcomes, Lean sites and the list of failed or uncompleted tests.
See [coverage.csv](coverage.csv), [BLOCKERS.md](BLOCKERS.md) and
[research.md](research.md) for ownership and measurement limits.

- The joined release and Wasm builds each have 2,070 Lean approvals
  and 1,052 sites retaining checks.
- All 4,368 differential and boundary tests passed native optimization,
  forced-check sanitizers and Pilot. All 3,233 command cases passed
  Wasm. The native harness checked stdout, stderr, merged order and exit.
- Twelve native readers each passed one million generated inputs plus
  128 invalid single-byte probes. Reference readers use the original
  rows and guides. Most generated commands exercise flag handling.
- The checks rejected 16 deliberate K faults and 16 adapter bypasses.
  One kmutate sample per file rejected 18 of 19 changes. The remaining
  signedness change is equivalent for zero-extended u32 input.
- Seven card tests and two function unit tests passed through K.
- The aggregate npm gate exceeded its 60-second budget. The component
  runs passed seven budget categories, 22 cap tests, issue format and
  2,171 references in 328 documents. Git's whitespace check passed.

## Integration

The check keeps the original Rust tests and builds adapters in a
private copy of the pinned tree. The surrounding compiler and runner
remain Rust. Each full invocation includes the exact-agent-mcp dependent.
The it binary aborts on stack_depth::deep_whens_fit_a_small_stack.
The harness runs the assigned modules separately and bisects unfinished
cases to distinguish the crash from ordinary failures. The main target
and focused results overlap. Do not add them together.

| Check | Stock Rust | Rust tests through K |
|---|---|---|
| Contract cases reported directly by Cargo before supplemental runs | 1,794 passed, 82 failed, 1 ignored | 1,794 passed, 82 failed, 1 ignored |
| Main integration binary after recovering skipped cases | 1,819 passed, 107 failed, 1 ignored, 1 abort | 1,819 passed, 107 failed, 1 ignored, 1 abort |
| Focused vocabulary and documentation | 55 passed, 6 failed | 55 passed, 6 failed |
| exact-agent-mcp | 19 passed | 19 passed |

Neither run has an exclusive failure. The same 307 arguments were
captured in both. Each Cargo invocation returned 101. The six failed
targets were compile_cost, it, llp1248_wave1, pages, ported and vnext.
In the focused run 49 vocabulary cases and all six documentation cases
passed. The failures concern outline-width, two unlisted contextual
fixtures, retired terminology in native-views.md, toast material
placement, the negative min hint and the size of the send answer.

The full check was run in stages under compiler update 6. The
differential and mutation stages passed. The integration gate returned
1 when collecting the two red suites. No reference assertion or
threshold was adjusted. The aggregate npm wrapper also timed out,
as recorded in BLOCKERS.md.

The frame microbenchmark regressed in each of six pairs. Mixed
lookup, card and catalogue measurements favored K in the sampled
in-process comparison. Different indexing strategies, LTO and shared
host load leave adoption parity unresolved. Keep Rust in place until
the reference blockers, integrated costs and review requirements are
resolved. No independent reviewers were convened under this lane's
instructions.
