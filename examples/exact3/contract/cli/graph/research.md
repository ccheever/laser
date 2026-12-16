# Contract source graph study

Type | Research
---|---
Status | Draft
Systems | Exact3, Language, Interop
Author | Codex
Date | 2026-12-15

[observed] Scope follows LLP 0042#how-the-work-is-organized and the
[graph handoff](../LEAD-NOTES.md#graph). LLP 0041#decision retains
shipping Rust. LLP 0041.004#one-decision-before-verification motivates
u32 indices and u64 byte counts. LLP 0037#results-and-decisions motivates
checking the returned contents independently of proof counts.

[inferred] Primary section workload is deciding whether code sits beside
the entry from two file facts and two declaration counts. Compare the
same decoded facts in optimized Rust and K, alternating order over 21
pairs. Report median paired difference, range, a Rust repeat and storage
per input. Compare the shipping filesystem call separately. No replacement
without a reproducible win or evidence of identical work and integrated
cost on all workloads. The machine is shared.

The lane brief precludes reviews. Astra 6.3, Fable and Neon seats remain
open. This is an author assessment.

## Design selection

[observed] 54 observations from Contract code_beside and design_path
passed the three arms and Wasm. All 24 mutations failed. The manifest
and directory provider still supply facts. Ordered case inputs include
13 literal dataset fixtures, malformed JSON, empty containers and seeded
file presence. See [pairs](oracle/bench.csv). Median time in ns per
160,000 calls was 373292 Rust, 233125 K with the generated binding,
371542 Rust repeat. Paired K minus Rust ranged from -615709 to 118500
ns with median -133793. Both decisions take two booleans and two u32s
(10 logical bytes), return one boolean and allocate no heap. The ABI
also checks a status. The shipping call including filesystem reads
took a median 2635167 ns per 100 calls on the last fixture.

[inferred] The sign changes and repeat variability make adoption
premature. The shipping workload also includes path and JSON work.
Scalar selection needs no new syntax or compiler change.

## Static data

[inferred] Measure 100,000 accepted relative specs over four paths in
21 alternating pairs with the same repeat and median rule. Compare
against the original spec tests and Path extension match extracted
unchanged from the Rust method. K checks UTF-8 at its byte boundary.

[observed] A first replay of the Rust cases gave 30 passes and one
failure across the first two modules. All arms returned false on
\`test_cli_graph_file_25\` for \`./.../x.md\`. The harness checked only
the immediate parent. Component ancestry fixed the supplied completion.
All 30 static tests then passed on the three native arms and Wasm,
including a one-row source arena that refuses the next cache insertion.
The Rust oracle keeps the original diagnostic ID, source count and
consultation count. The generator compares the original Rust predicate
on a million seeded valid UTF-8 paths. It does not exercise a million
filesystem operations.

[observed] All 40 sampled static mutations failed. On accepted specs
the median Rust and K times were 3049709 and 4280042 ns per 100,000,
with a Rust repeat of 3053542 ns. Paired median difference +1159542 ns.
See [raw samples](oracle/spec_bench.csv). Both borrow bytes and allocate
no heap on this path. The extra UTF-8 walk and checked ABI are included
in K. The source row holds five u32 fields and a cache entry holds four.
The session supplies interned bytes. No integrated memory or speed win
established. No new language change proposed.
