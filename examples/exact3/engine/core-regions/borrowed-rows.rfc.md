# Lend an initialized prefix of local numeric rows

**Type:** RFC
**Status:** Draft
**Systems:** Language, Exact3
**Author:** Codex
**Date:** 2026-12-15

Local subproposal of [the regions study](research.md#compiler-update-6).

## Motivation

[observed] Compiler 335a4d45 accepts a numeric record slice at the
export boundary. In a K test, calling `table.as_mut_slice()` on a
local FixedArray of these records or an Arena after one push gives
LSR0107. A single edited row works. This makes it harder to run the
same multirow state transition on caller-supplied and local storage.

```
pub record CrRow:
	slot: u32
	id: u32

pub fn put(edit rows: Slice[CrRow]) -> bool:
	if rows.len==0: return false
	rows[0]=CrRow(slot: 1, id: 7)
	return true

pub fn test_rows() -> bool:
	var table: Arena[CrRow]=arena_new(0)
	if not table.push(CrRow(slot: 0, id: 0)): return false
	return put(edit rows: table.as_mut_slice()) and table[0].id==7
```

## Experiment

[inferred] Extend the scalar method to fully initialized numeric
rows eligible for an edit slice. Expose exactly the initialized
length. Keep one exclusive loan through return, disallow a concurrent
push or read from the owner, and reject escape through a field or
result. Do not expose capacity or promise rollback on ordinary false.

Check zero, one and full lengths, a denied push, edits followed by
false, entry refusal before edits, overlapping loans and attempted
escape. Require native O3, sanitizer, Pilot and Wasm agreement with
Lean verification. Compare allocation, copied bytes, code size and
paired elapsed times with direct arena editing and scalar projection.
Reject a lowering that silently copies the table. The experiment
does not change native slice widths or retain foreign owners.
