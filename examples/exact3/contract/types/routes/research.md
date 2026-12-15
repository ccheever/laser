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

The strengthened page tests rejected all 40 independent changes.
The [initial benchmark](oracle/bench-pages.txt) used four callee names.
The predicate took 260.06% longer (95% paired interval +250.95% to
+263.76%). Four calls allocated 1,024 bytes in four requests against
zero in Rust. The repeat control changed −0.08%. The 32-slot checker
changed −0.23% (−7.23% to +0.86%) with identical allocation counts
and 166,300 requested bytes. That checker omits route pages. The
interval around zero cannot establish route performance.

## Route table and guard checks

The next run covered 805 observations. All 136 tests passed on all
four targets. All 14 directed mutations were rejected, and all four
suppressed exports were detected. The unmodified types and analyzer
suites passed. Table construction projects parent indices as two words
to preserve invalid inputs on a 64-bit host. The vendored route code
checks the entire table and resolves URLs, including closed domains.
The first audit found short loans with extra or missing rows and too
few output bytes. The strengthened suite rejected 39 of 40 changes.
The remaining change is equivalent at exactly four output bytes.

The guard layer takes identifier sets and resource references from the
syntax library and supplies root declarations in source order. K decides
which guards to infer and chooses the diagnostics. It checks link window
policies before hrefs, and interpolations before the first query or
fragment boundary. A first scan found five unchecked input truncations.

## Expressions and paths

The next run matched 1,715 observations in 291 tests per arm,
including Wasm. It rejected 32 directed faults and detected all
ten suppressed bindings. The query inventory replays every file
containing searchParam in the app, reference and corpus trees.
A separate fixture includes duplicate occurrences, a route header
outside the executable regions and an optional members component.
The input uses syntax walks. K restores section order, tests names
and returns indices into the borrowed expressions.

The path projection uses separate loans for values, type declarations
and the route table. Named arguments occupy a stable ordered index
in the route workspace. Its worst case has quadratic comparisons,
as does the original duplicate scan. K allocates linear storage.
Type inference starts only after validation by rtPath. Template
diagnostics use syntax enter and exit events so nested expressions
write to one buffer. The runtime adapter compared all 1,866
observations and detected each of twelve suppressed exports.
