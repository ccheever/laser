# Fixed arrays of plain records in flex replay

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Verification
**Author:** Codex
**Date:** 2026-12-15

[observed] The [flex study](research.md#distribution-and-ownership)
uses four scalar arrays to carry a line across single-credit calls.
The compiler rejects FixedArray of a record with LSR0102. The borrowed
slice used by production already accepts FxTarget elements.

[inferred] Trial the existing syntax for fixed-size, local arrays of
plain integer records whose fields all admit zero. Require checked
layout size and alignment, definite initialization before read, and
the same index guards, lifetime and disjoint edit rules as for scalar
arrays. Reject owners, references, hidden invariants, overlapping
edits and frames over target limits. Do not add a new allocation path.

```text
var rows: FixedArray[FxTarget, 128]=fixed_new()
rows[0]=fx_target(base: 0, low: 0, high: 1, grow: 0, shrink: 0)
```

[inferred] Compare the current runner and a single mutable line with
the same vectors, split points, bad indices and overflow seeds. Exercise
native, sanitizer, Pilot and Wasm. Test rejected aliases, stale schema,
excess frame size, invalid zero and reading beyond the initialized
prefix. Compare emitted copies, build time, runtime and stack high
water with fixed Rust storage. The full array costs 5,120 bytes versus
2,560 bytes for four scalar arrays plus the borrowed vector. Keep the
current runner if simplification costs excessive stack or weakens checks.
This is a local proposal. No compiler change or speedup is claimed.

## Compiler 9d7587d8 follow-up

[observed] Both native64 and wasm32 compiled a 32-element local
array of the flat FxTarget fields with two of two sites approved.
The original 128-row reproduction now reports LSR1003 on both
targets, "local record arrays exceed 4096 bytes in this function
(5120 requested, 4096 left)". The compiler now covers smaller
arrays. Keep the scalar distribution replay for the full capacity.
The following body uses a local copy of the fields in shared.lsrk
and compiles with `laser build trial32.lsrk --release --lean`.
Repeat with `--target=wasm32`. Replace both 32 bounds with 128
to reproduce the limit.

```text
record FxTarget:
	through: u64
	sign: i32
	base: i32
	low: i32
	high: i32
	grow: u32
	shrink: u32
	size: i32
	frozen: u32

@export_abi
fn trial(index: u32) -> i32:
	facets no_gc
	requires index<32
	var rows: FixedArray[FxTarget,32]=fixed_new()
	rows[index]=FxTarget(through: 0, sign: 1, base: 1, low: 0, high: 1, grow: 0, shrink: 0, size: 1, frozen: 0)
	return rows[index].size
```

## Compiler 3214567e follow-up

[observed] The [sibling test](shared/test_targets.lsrk) now
imports the original FxTarget and lends two local rows directly
to the published edit and read operations. It passed on native
optimized, sanitizer and Pilot arms. The same caller builds on
wasm32. This resolves the imported array case within the current
limit. The full 128-row replay still exceeds the local byte budget.
The production table must also persist across offers, so it uses
a borrowed span. No larger local limit is requested for this port.
