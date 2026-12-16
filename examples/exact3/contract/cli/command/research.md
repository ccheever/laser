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
