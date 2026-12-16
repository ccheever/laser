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
