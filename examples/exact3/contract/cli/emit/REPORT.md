# Contract CLI emit

The experimental K port covers all three assigned source files. The
Rust and TypeScript writers now drive their dependency requests in K.
The module writer was already complete. Keep shipping Rust. The full
suite gate and the performance gate remain open.

## Highest evidence rung

| Rung | Files | Brief lines | Scope |
|---|---:|---:|---|
| 0 | 1 | 190 | Three compiler and runner tests with no writer call |
| 1 | 0 | 0 | No build-only rows |
| 2 | 5 | 2362 | Three complete sources, one replayed test file, one partial test file |
| 3 | 0 | 0 | Full integration gate blocked |
| 4 | 0 | 0 | Reserved for the coordinator |
| Total | 6 | 2552 | 1653 source and 899 test lines |

Use the brief's line counts. Rung 2 includes the entire partial test row.
Six rust_shapes cases and eight direct typescript cases have isolated
replays. Two TypeScript subprocess cases use the same declaration input.
The other two check static documentation and source diagnostics. See
[coverage](coverage.csv) and [blockers](BLOCKERS.md) for the line shares
and [the handoff](NOTES.md) for the dependency calls still served by Rust.

## Evidence

Compiler 9d7587d8, Exact3 fa6a2bcc and rustc 1.100.1. Native and Wasm
release builds passed Lean with 1532 approved sites and 850 runtime
checks. The replay passed 159 tests on optimized native, ASan/UBSan and
Pilot with no exhausted cases. All 103 whole answers passed with exact
space and refused with one byte less on native and Wasm. Of these, 60
came from the 21 passing harvest tests and 43 from typed diagnostic
fixtures. There were 53 ordinary refusals. The pinned Unicode table,
nine field spellings and a million pairs of names also matched.

A second differential check generated one million plans and compared
all six writers. All six million answers agreed, including 24,391 Rust
default refusals and 262,195 option refusals. The generator exercises
option combinations, malformed and nested JSON, duplicate keys, Unicode
and control characters.

The seeded audit sampled two changes per executable file. Tests caught
27 of 28. The remaining edit replaced true with true. All 23 targeted
mutations failed their tests. The additional runtime check compared
3,032 answers or batches, including one million editor, parameter and
design inputs apiece. All matched and all 3,032 controls returning
the right answer without calling K were rejected.

The full check returned 1. Stock Rust and the adapter each passed 2,276
Contract tests, including all 21 assigned cases, and all 19 dependent
exact-agent-mcp tests. Each ignored two and failed the same 116. There
were no adapter-only failures. See [evidence](evidence.json) and the
[suite output](oracle/suite-output.txt.gz). The editor retention fix
landed during the stock run, before the adapter was built. The corrected
library was replayed, tested through Cargo, timed and mutation-checked.

The combined repository gate timed out after 60 seconds during reference
validation. Its components passed separately with seven budget categories,
22 regression tests, issue formatting, and 2028 references in 299 LLP
documents. All npm commands for this pass were offline. The earlier
handoff's npm update notifier made an unrequested registry metadata
request outside the lane's network allowance. It installed no packages.

## Cost and decision

Median paired integrated K/Rust time was 2.93 for Post bindings, 2.06
for Upload and 2.08 for TypeScript. Combined process peaks ranged from
8,683,520 to 9,388,032 bytes. The TypeScript section interval includes
one. No primary workload established parity. Keep Rust in production.
See [research](research.md) and [samples](bench.json) for the section
timers, intervals, memory limits and optimization candidates. The lane
brief excludes reviewers. Astra, Fable and Neon seats remain open.
