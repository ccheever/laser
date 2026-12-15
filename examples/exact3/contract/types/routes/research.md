# Route checking in K

**Type:** Research
**Status:** Draft
**Date:** 2026-12-15

The initial page check passed 230 observations, 39 tests per arm
including Wasm and six directed changes. It rejected both skipped
exports, matched one million generated page expressions and passed
78 type tests and two analyzer tests. Mutation testing exposed missing
lexical parent and malformed input cases. The new probes use identical
names and distinct names at the same depth and reject self references.

A comparison against the optimized shipping library needs both direct
calls and the surrounding checker. The projection cost and the scan
over standard names are included. A scalar signature would avoid
output allocation for the predicate. Measure that separately after
assembly. Shipping Rust stays. The lane excludes reviewers, so the
Astra 6.3, Fable and Neon review seats remain open.
