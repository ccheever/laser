# Preserve a constant stride bound in a checked row offset

**Type:** RFC  
**Status:** Draft  
**Systems:** Compiler, Language  
**Author:** Codex  
**Date:** 2026-12-15  
**Parent:** [Render core port study](research.md#depth-fitting)

## Case

[observed] The camera loan has four rows and seventeen words per row.
This small function reproduces the missing proof at dc92ac9.

```text
pub fn rc_place(n: u32, edit cameras: Slice[u32]) -> u32:
	facets no_gc
	if n>=4: return 4
	let at=n*17
	if cameras.len<at+17: return 3
	cameras[at]=1
	return 0
```

[observed] Saving this as stride.lsrk and running
`laser verify stride.lsrk --lean --json` approves two of three sites.
At the addition the verifier emits the following residual.

```text
cannot prove `at <= 4294967278` from cutpoint facts: at - 17*n <= 0, cameras.len >= 0, n >= 0, n <= 3, at >= 0
```

## Proposal

[inferred] When a checked unsigned multiplication by a known positive
constant has passed, derive an upper bound on its result from the
existing interval of the operand. Use mathematical integers to derive
the product. Require a replayable certificate using the operand bound
and multiplication facts. Here the certificate combines n ≤ 3 and
at ≤ 17n to yield at ≤ 51. This is sufficient for at + 17. Keep the
slice length test and the store's ordinary bounds proof. No syntax,
wrapping behavior or calling convention changes.

## Rejection tests

[inferred] Verify the example without the redundant guard. Reject
the same proof if n is unrestricted, a branch widens n before the
multiplication, or the stride and upper bound allow the addition to
overflow. Never reuse a bound across reassignment or an unchecked
wrapping product. Check both u32 and u64. Compare site counts and
the generated branch count to the explicit guard version. Measure
verification time on the full joined schedule. Reject a change that
accepts an unsafe index, loses an existing certificate or produces
a runtime cost. Until then keep the direct guards in K.
