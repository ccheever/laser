# Preflight fixture report

All four assigned files are **partial at rung 2**. They contain 85 tests
and 3,793 physical lines. No files are at rungs 0, 1, 3 or 4. No full-file
replay or adoption is claimed. Retain shipping Rust.

## Audit

1. Laser 3214567e and rustc 1.100.1 ran the comparisons. No flagged lines or f32 arithmetic occur in this group.
2. Full check, K-only check and benchmark used a macOS arm64 archive. The SHA-256 hashes of all 59 group files were unchanged. Linux x86-64 was unavailable here.
3. With RUST_TREE unset and a separate output directory, all 495 tests passed on each of the three K arms and Wasm.
4. All six probes rejected a stock answer without a K call and detected an individually corrupted K return. The probes share one stock build. Rung 3 remains blocked.
5. The [four unique rows](coverage.csv) use newline counts. [Evidence](evidence.json) records the observed versions, commands and counts.
6. One million comparisons per entry agreed for packed order, JSON and lexing. Refusal counts were 683,159, 375,019 and 674,310 respectively. Short storage precedes malformed input at each row.
7. The changed order tests rejected 39 of 40 mutations, 33 at the fast stage. The unchanged turn sweep retained 35 of 40. No timeouts. The [ledger](mutation-survivors.tsv) explains all six equivalent edits.

## Scope of passing comparisons

Each arm ran 302 distinct lexer projections, 82 manifest serializations,
109 order and boundary tests and two callback tests. The optimized,
sanitized and Pilot entries completed. WebAssembly ran the same tests
in Node. Lean approved 2,185 sites across the five native joins with
1,231 residual checks. The four Wasm test builds recorded 1,932
approved sites and 909 residual checks. These totals include shared
modules in each build. The separate seeded native comparison also checks lexer
payloads, token spans, invalid UTF-8 positions and refusal text.
[Research](research.md) details the isolated ordering benchmark.
The median K/Rust ratio across 15 pairs was 0.519 on 22 packed
diagnostics with 176 scratch bytes per arm. This cannot establish
performance equivalence to the shipping system.

## Integration and blockers

All 1,196 stock and adapted observations matched. The stock capture
also matched the committed bytes. Each capture harness passed 86 tests
including two supplemental cases, with the same single failure.

The selected unmodified stock and adapted tests each passed 84 of 85.
Both reported Cargo exit 101. In miswiring.rs at line 617,
a_template_location_names_its_path calls unwrap_err on an Ok plan.
The [panic output](oracle/stock-failure.log) matches after normalizing
the thread number. The harness retains that assertion and exercises
the five later inputs separately. The dependent exact-agent-mcp
passed all 19 tests in each build. The doc-test step now passes.

The targets group lacks cli_preflight, package selection and saved
admission. The driver, command, manifest and analysis groups still lack
their producers. Rust parses and lowers programs, ranks warnings,
constructs plans and hosts filesystem operations. The scratch transport
checks u32 lengths and cannot stream a larger store. See
[blockers](BLOCKERS.md) and [integration notes](NOTES.md).
Connect those producers and rerun the comparison before claiming replay.

## Repository checks

Three combined npm runs exceeded the 60-second limit. Two reported
ETIMEDOUT during the budget self-tests and at the subsequent issue
and reference steps. The third passed through issue format before
timing out on references. Running the components separately passed
the budget scan, all 22 self-tests, issue checks and 2,373 references
in 337 LLP documents with zero errors or unchecked references.
