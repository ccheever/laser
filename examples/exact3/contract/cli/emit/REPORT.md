# Contract CLI emit

The experimental K writers cover Rust shapes, module bindings and
TypeScript declarations. Keep shipping Rust. The complete suite fails
on stock Rust and the adapter. No adoption or independent review is
claimed. See [coverage](coverage.csv), [checks](evidence.json),
[research](research.md) and [blockers](BLOCKERS.md).

## Highest evidence rung

| Rung | Files | Brief lines | Scope |
|---|---:|---:|---|
| 0 | 1 | 190 | Three compiler and runner tests without a writer call |
| 1 | 0 | 0 | No build-only rows |
| 2 | 5 | 2362 | One complete source, two partial sources, one replayed test file and one partial test file |
| 3 | 0 | 0 | Full suite fails |
| 4 | 0 | 0 | Reserved for the coordinator |
| Total | 6 | 2552 | 1653 source and 899 test lines |

These counts use the line totals from the brief. The five rows at rung 2
include partial files. Only module_rust.rs is complete. Six of six
rust_shapes.rs cases and eight of twelve typescript.rs cases have direct
vector evidence. The two subprocess cases also run under integration.
The two remaining cases concern documentation and analysis. All three
typescript_refusals.rs cases require compiler or runner behavior.

## Evidence

The stages ran separately. The complete check command is expected to
return nonzero. It retains failures in evidence.json. The committed
[suite output](oracle/suite-output.txt.gz) includes the initial stock
attempt, paired stock run and both adapter runs with local roots elided.

* The repository check passed all seven budget categories, 22 regression
  tests, issue formatting and 1980 references across 299 LLP documents.
* Lean approved 1433 of 2202 sites on the release builds and left 769
  runtime checks. Both native and Wasm built.
* All 21 harvest tests passed, including three added input families.
  The 60 answers include 10 refusals. All 108 tests passed on optimized
  native, ASan/UBSan and Pilot with zero exhausted cases. Exact and
  one-byte-short calls passed for all 60 vectors on native and Wasm.
  The pinned Unicode table and nine field spellings matched. One million
  seeded inputs exercised both type and field conversion.
* The seeded audit refused 23 faults in 12 executable files. The 24th
  changed true to true. The 21 separate directed trials all produced test
  failures without exhaustion. The earlier reversed-tape mutant hit
  Pilot fuel and is reported separately in research.md.
* Cargo first aborted the stock it binary on stack overflow. Both
  comparison arms then used the same opt-level 1 override for contract,
  contract-syntax, contract-analyze and contract-lower. The test sources
  and assertions stayed unchanged. Each arm passed 2276 Contract tests
  and all 19 exact-agent-mcp tests. All 21 assigned tests passed. Both
  failed the same 116 Contract tests and ignored two. The failures span
  compile_cost (1), it (107), llp1248_wave1 (1), pages (1), ported (2)
  and vnext (4). See the failure names and output in evidence.json.
* Across 15 pairs per workload, median integrated time relative to
  optimized Rust was 2.78 times for Post bindings, 2.38 for Upload and
  1.19 for TypeScript. Combined peak RSS ranged from 8290304 to
  8912896 bytes. [Raw pairs](bench.json) include repeats and intervals.

## Remaining dependencies

The adapter obtains compilation, path, module and Forma results in Rust.
It revalidates plans, formats the dependency error and resolves action
code. The symbol client retains generic Rust helpers. The driver, graph,
analysis, command and editor joins, plus compiler and runner coverage
for non-emitter cases, are outside this group's files. The modules
group's new op 4 can supply generated rows at the joint adapter boundary.
See [NOTES.md](NOTES.md). The compiler's missing mutable word-arena
loan has a caller-backed workaround. The brief excluded other reviewers.
The coordinator still needs a passing stock suite and a full joint
comparison before reconsidering rung 3.
