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

## Audit checklist

1. **Toolchain.** Merged the local integration branch and reran with the environment's Laser 3214567e and Rust 1.100.1. No flagged route files or local f32 arithmetic occur in this group.
2. **Clean archive.** Used `git archive` of fe5088f487 on macOS arm64. All 54 group files retained their SHA-256 hashes and timestamps. The check writes under `$CARGO_TARGET_DIR/vnext-audit`. Linux x86-64 was unavailable for a second host run.
3. **K alone.** The `k-only` command consumes the committed vectors with RUST_TREE unset. It builds all five replay modules, the scanner and the repair ABI.
4. **Runtime.** The sole adapter entry calls cli_vnext_page. A poisoned K result reached its caller. Both a skipped call and a discarded result failed the control. No rung 3 claim.
5. **Coverage.** Each of six physical file counts matches wc -l and each path occurs once across 762 tracked ledgers. All rows remain partial at rung 2.
6. **Limits.** A bounded token page replaces the input-sized five-word allocation. Tests cover continuation, stack growth, overflow, UTF-8, stale revisions and short outputs. Inputs beyond the u32 byte-offset range are refused.
7. **Mutations.** The fast stage rejected 146 changes. The full replay rejected two more. The single equivalent survivor has an entry in mutation-survivors.tsv.

## Results at Exact3 fa6a2bcc and Laser 3214567e

* All 30 original test functions and two extra probes supplied 561
  observations. The harness checks the regenerated corpus before replay.
* Each of optimized native, ASan/UBSan, Pilot and Wasm passed 856 K
  tests. They cover 329 scan checks, 259 queries on Rust syntax trees,
  189 compile and diagnostic checks, 69 fixture checks and 10 repair
  checks. Lean verification approved 5,302 sites with 1,251 residual
  checks. Both the native and Wasm builds approved 5,887 sites with
  1,594 residual checks. See evidence.json and oracle/k-only.json.
* Both scanner paths compared 1,000,020 seeded inputs, including
  21,740 invalid UTF-8 cases. They matched 6,894,446 tokens. The
  generator also checked 1,000,000 cases each for text, view IDs,
  unavailable-source errors, ordered edit application and CST queries,
  plus 54,476 stale-revision refusals.
* The sweep rejected 148 of 149 changes with no timeout. The one
  equivalent change affects the unreachable short-digest return in
  repairs.lsrk. Both deliberate adapter bypasses were detected.
* The projected-text benchmark measured 100,000 calls per sample.
  Median K time was 5.33 ms against 2.61 ms for Rust and 2.72 ms for
  its repeat. Peak resident memory was 2,048,000 bytes for K and
  2,064,384 bytes for Rust.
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
