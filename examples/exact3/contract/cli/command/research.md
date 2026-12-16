# Command group experiment for LLP 0042

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Compiler, Interop
**Author:** Codex
**Date:** 2026-12-15

## Scope and decision rule

[observed] The command group owns eight paths in the CLI plan. The
assignment counts newline characters. The incoming ledger included
one extra empty segment per file. Use the assigned 2,640 lines.

[inferred] Use the Rust options test and generated argv as the primary
section workload. Measure alternating pairs of optimized runs including
ABI costs with already materialized argument storage, and a Rust repeat
as noise control. Report paired medians, uncertainty and memory. Require
a clear win on both the section and the integrated command before
adoption. A missing integration or an inconclusive interval retains Rust.

[observed] Relevant current studies are LLP 0041#parallel-handoff and
LLP 0041.004#conversions. The frozen group interface uses u32 for indices,
u64 for totals. LLP 0037#can-the-writer-describe-its-result motivates
checking output bytes and counts independently. No new syntax proposed.
The lane brief excludes reviewers and remote commands. Astra 6.3, Fable
and Neon seats remain open. All assessments here are the author's.

## Build options

[observed] The original five options tests supply the first five
vectors. Extraction appends an observer to an unchanged build module
in scratch. An initial extraction included a dangling doc comment
("this doc comment doesn't document anything"). Ending at the warning
helper's closing brace fixed the oracle. The 65 differential cases
and a short-loan and malformed-input test passed all three arms and
Wasm. A seeded million additional native comparisons accepted 101,307
and refused the remainder. The parser allocates no heap and publishes
only after validating all constraints. It borrows text.lsrk from base
007 for validation. Repeated byte ranges are less concise than the Rust
iterator but leave no stored references to argv.

[observed] [Raw samples](oracle/options/bench.txt) include 15 triples
of 130,000 calls. Rust's result occupies 104 bytes and the K caller
reserves 32 output bytes. K also needs the flat argv. Both inputs were
already packed. Rust string validity is given and K checks UTF-8.
This is a loss on the section, with no evidence of integrated parity.
Retain shipping Rust. No language change proposed.
