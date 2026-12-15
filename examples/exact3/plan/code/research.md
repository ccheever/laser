# Plan code port study

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Exact3
**Author:** Codex
**Date:** 2026-12-15

Local contribution to [LLP 0042](../../../../llp/0042-parallel-exact3-port.research.md).
Scope is the four code-group files. The lane brief excludes other
agents, reviewers and remote commands. Astra 6.3, Fable and Neon seats
remain open. All interpretations here are the author's.

## Assembly and validation

[observed] The first roster slice checked every Stdlib and Opcode wire
value. Seven tests then exercised assembly, schema binding, the reader
and validation on three arms. The first run let the index comparison
change from >= to >. Adding a slot operand exactly equal to the row
count exposed it. The next run rejected all 25 changes. See
[evidence](evidence.json) and [mutations](oracle/mutations.tsv).
A separate four-byte Arena probe still fails on native. See BLOCKERS.md
in the lane root. The native assembler owner uses unbounded arenas.

[observed] PLAN.md fixes the shared types, order and reader implementation.
The schema dependency was absent at the first merge. I spent additional
work on the temporary schema transport in oracle/schema.py and a K
descriptor compiler. It takes table and enum spellings in order, binds
each operand and emits counts, page gates, widths by kind, table IDs and
enum bounds. The interpreter replaces Rust source generation with data
generation. No frozen checker output. The host still reads the JSON.
The full lane cannot replace the schema, codec or builder groups.

[inferred] Prefer this explicit join over multiple local record definitions.
The scalar and slice ABI needs copies of row projections. Check allocation
and ordering before treating a passing adapter as a performance result.
