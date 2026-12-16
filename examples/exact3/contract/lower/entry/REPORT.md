# Contract lowering entry report

Branch lane/contract-lower-g-entry. Integration base 31a620780c,
Exact3 fa6a2bcc, Laser 3214567e and rustc 1.100.1.
This is a blocked partial port. No source file is fully replaced.

| Rung | Files | Assigned Rust lines | Scope |
|---|---:|---:|---|
| 3 | 6 | 2,278 | Three partial sources (2,043) and three replayed support tests (235) |
| 2 | 0 | 0 | |
| 1 | 0 | 0 | |
| 0 | 5 | 1,579 | Cross-cutting tests awaiting the complete lowering pipeline |
| Total | 11 | 3,857 | Physical lines per the brief |

The aggregate counts an additional trailing segment per file, yielding
3,868 lines. Line counts measure assigned files, including unported
portions. The K implementation has 344 physical lines.

## Checks

* With the lane environment, run `./check.sh` in the entry group.
  Lean certified 235 of 334 sites in the reachable entry module.
  The other 99 checks remain at runtime. The 94 entry cases include
  79 distinct vectors from 106 Rust rows. All passed optimized native,
  sanitizer, Pilot and Wasm runs. Another 31 batches ran 1,963 support
  expressions on those four targets, with no mismatches.
* Stock and adapter runs of contract-lower each passed 205 tests with
  three ignored. Each exact-engine-origin run passed 177 with two
  ignored. Both suites used their original tests. The adapter called
  the K preparation, revisit and finish functions 791 and 332 times
  respectively. A separate capture run matched 626 inputs and 485
  outcomes from 34 cases byte for byte. Rust still parses the source,
  constructs and traverses the checked tree and builds the Plan.
* The checks rejected 15 explicit K mutations and 30 skipped or
  substituted adapter replies. The sampled sweep rejected 206 of
  211 mutations. Five equivalent changes are listed individually in
  mutation-survivors.tsv. No timeouts occurred in the final sweep.
* The ledger audit read all 186 paths. The repository check passed
  22 budget test cases, issue formatting and reference validation.
* `./check.sh bench` measured 1,048,576 package line lookups per
  sample. Nine pairs produced median times of 1,772,851 ns for Rust
  and 2,054,224 ns for K including the ABI. Combined peak RSS was
  81,120 KiB. This small lookup was slower in K.

## Remaining work

* cx.rs needs typed K storage for declared views, captured icon paths,
  reusable design scans, retained rows and leftovers during real jobs.
* entry.rs needs checked selective and inline expansion, component
  admission, carry, warning and asset producers, account finalization
  and CollectionPlan validation and encoding. In the overlay the two
  const tier methods are runtime calls. Const use is unverified.
* lib.rs needs the absent elements dispatcher, scoped inference,
  declaration and expression writers for the live builder, and the
  Forma walk from materialized designs to checked package references.
* attr_cuts and its legacy and press modules need the full attribute
  and mapped element walk. Press also exercises a parser refusal.
  The 1245 regressions need live state, reveal and design checks.
  The 1254 data and SVG cases need checked data and SVG arm hoisting.
  These test cases run in mixed integration. All five files stay
  open until every input can run through the K pipeline.
* The parent's 642-file assembly failed with eight unknown-function
  diagnostics. The collections helper alone then exposed two shadowed
  scale imports. The qualified scratch join passed with zero diagnostics.
  Its three modules passed Lean verification with 36,711 of 58,388
  sites certified. See oracle/join_probe.json for the source hashes.
  The lead must apply the assembly change in NOTES.md. Shared sources
  were left unchanged.

The exact aggregate failures are in oracle/combined-failure.log and
oracle/collections-failure.log. The first adapter run with mutation
validation stopped on FileNotFoundError for mutation-survivors.tsv.
The reviewed file now passes. The first large Wasm test build hit
a 65,536-byte stack limit. Its 512 KiB test stack permits the full
input. See research.md for earlier build and probe diagnostics and
evidence.json for the successful commands, counts and pins.
