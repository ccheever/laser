# K rejects equivalent guards on checked rounding steps

**Status:** Closed
**Resolution:** Laser K left main on 2026-12-29 and isn't worked on any more. Its compiler and ports are at the tag archive/k-2026-12-29. Not mended there.
**Systems:** Verification, Compiler
**Author:** Codex
**Date:** 2026-12-14

[observed] In the [Exact3 geometry port](../llp/0038-exact3-line-breaking.research.md#line-geometry) two checked arithmetic steps require a rewrite to certify. Run each example separately as `laser verify adjust.lsrk --lean --json`. The two versions in each pair have the same guard for these pure expressions.

## Lower bound

Leaves an arithmetic obligation open.

```
@export_abi
fn adjust(n: i32, x: f64) -> i32:
	facets no_gc
	certify no_alloc, no_trap
	if n>= -2147483647: return n-1
	return n
```

Certifies.

```
@export_abi
fn adjust(n: i32, x: f64) -> i32:
	facets no_gc
	certify no_alloc, no_trap
	if n> -2147483648: return n-1
	return n
```

## Upper bound with a float comparison

Leaves an arithmetic obligation open.

```
@export_abi
fn adjust(n: i32, x: f64) -> i32:
	facets no_gc
	certify no_alloc, no_trap
	if n<2147483647 and x>i32_to_f64(n): return n+1
	return n
```

Certifies.

```
@export_abi
fn adjust(n: i32, x: f64) -> i32:
	facets no_gc
	certify no_alloc, no_trap
	if x>i32_to_f64(n):
		if n<2147483647: return n+1
	return n
```

[inferred] Reproduce in both verifier paths before choosing a fix. Preserve short-circuit evaluation and the proof of safety for negation. Keep negative controls where the lower bound includes i32::MIN, the upper bound includes i32::MAX or the conjunction becomes a disjunction. A runtime check must remain wherever overflow is possible.
