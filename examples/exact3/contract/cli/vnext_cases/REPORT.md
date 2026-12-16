# Contract CLI vNext fixture handoff

**Stopped at partial rung 2.** The six assigned files are tests and
remain in Rust. These are line counts for the files touched by the
comparison. No production Rust source or complete test replay is claimed.

| Highest rung | Files | Assigned Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 partial | 6 | 4,143 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

## Results at Exact3 fa6a2bcc and Laser 3214567e

* All 30 original test functions and two extra probes supplied 561
  observations. The harness checks the regenerated corpus before replay.
* Each of optimized native, ASan/UBSan, Pilot and Wasm passed 851 K
  tests. They cover 326 scan checks, 259 queries on Rust syntax trees,
  189 compile and diagnostic checks, 68 fixture checks and 9 repair
  checks. Lean counts and residual checks are in evidence.json.
* The native differential scanner compared 1,000,000 seeded inputs,
  including 21,740 invalid UTF-8 cases. It matched 6,648,346 tokens.
* The sweep rejected 108 of 109 changes with no timeout. The one
  equivalent change affects the unreachable short-digest return in
  repairs.lsrk. Both deliberate adapter bypasses were detected.
* The projected-text benchmark measured 100,000 calls per sample.
  Median K time was 6.74 ms against 2.81 ms for Rust and 3.05 ms for
  its repeat. Fresh processes both peaked at 2,064,384 resident bytes.
  This is a fixture measurement. See research.md for limitations.

The repository check passed all seven budget categories, 22 regression
tests and issue formatting. The reference check covered 337 LLP documents
and 2,373 references with no errors or unchecked references.

## Integration and failures

The scanner is the only Rust body replaced in the Cargo runs. The K
scanner export is present in the six linked integration executables
and absent from the corresponding stock executables. Both builds gave
the same test names and outcomes.

| Suite | Passed | Failed | Exit |
|---|---:|---:|---:|
| contract, vnext | 17 | 4 | 101 |
| contract, it filtered to llp1259 and llp1261 | 9 | 0 | 0 |
| exact-agent-mcp, all targets and doctests | 19 | 0 | 0 |

The pinned vNext failures also occur with untouched Rust. Two runner
boots report `unrepresented style alternative for style.transition`.
Another reports `implement missing format-7 constructs: {"regions.style-binding.computed": 1}`.
The shop fixture reports `apps/shop/app.contract drifted from` the
canonical formatter. NOTES.md identifies each assertion. The full
stock-vnext.log and joined-vnext.log are in the check's scratch output.
A successful differential comparison still records these four failures.

## What blocks full replay

The driver and edits groups contain only assignments. The driver must
produce compilation results, warnings, all-errors diagnostics and plans
for all six files. The edit group must generate reports and suggestions,
apply multi-file transactions and recheck them for llp1223_003. The
current K pass applies a recorded revision's single-file edits. Rust
also supplies grammar trees, preview verification, why results, session
overlays and runner state. The harness preserves those observations for
the producer joins. Per-file details are in coverage.csv and NOTES.md.

Next, connect the producers to the recorded inputs and compare their
outputs, then run the full unmodified contract and dependent suites.
The four reference failures need resolution before those runs can pass.
