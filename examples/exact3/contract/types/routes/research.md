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

## Declarations and publication

The syntax projection carries offsets for the original spans and
parameter lists. The checker has two phases around table validation.
The provisional domain mask protects validation order. A second call
computes the publication prefix even if a later row fails. This
preserves the mutations visible through Shapes. The inherited guard
walk keeps its own active and visited flags. Its explicit stack uses
linear space, though scanning a deep chain repeatedly can be expensive.

The first proof failed on combined redirect and publication loops.
Moving the overlap search and publication into separate functions
removed the cutpoint failures. The module assembler also found
a dependency cycle through enum validation. The validation helper
now sits with the graph traversal. Current code needs no change to
the language. The main ergonomic cost is keeping record positions
synchronized across K and the projection. A typed view over the
existing private word layout is worth trying before proposing syntax.

## Paired baseline

The [route runs](oracle/bench-final.txt) rotate three optimized arms
and drop the first three rounds. The two Rust arms use the same
shipping bodies, which implement the equivalent public operations.
The adapter arm includes projection, scratch loans and reconstruction.
Intervals cover 21 paired samples. Allocation traces count requested
bytes separately from timing. They omit stack use and retained size.

| Operation | Time change | Paired 95% interval | Rust repeat | Requested bytes, Rust to K |
|---|---:|---:|---:|---:|
| Page predicate | +414.97% | +409.64% to +447.67% | 0.00% | 0 to 1,024 per four |
| Path expansion | +20,215.34% | +19,236.29% to +21,224.62% | −0.91% | 1,006 to 287,421 per four |
| Checker with 16 routes | +267.69% | +253.15% to +279.11% | −0.01% | 233,972 to 798,628 per four |
| Checker with 16 actions | +1.50% | +1.34% to +2.12% | 0.00% | 166,300 to 167,352 per check |

The path workload rotates four lookups in a sixteen-row table. K
rebuilds the route index and copies strings on every inference reply.
Rust borrows the existing table. Both return the same four parts.
The strongest next experiment is to keep one validated table alive
for a whole checker pass and lend it to a resumable path expansion.
A scalar page predicate could also avoid the output allocation.
Recheck these ideas against the integrated workload after profiling.
The checker with routes made fewer allocation requests (2,732 versus
4,148 per four runs) but requested more bytes. Keep Rust.

## Verification and boundary audit

The first complete replacement passed 2,484 comparisons, 422 tests
per arm, all 72 directed mutations and all 14 export suppressions.
One million generated cases per operation checked pages classification
and source, declaration, literal and template locations and path expansion.
The scratch library passed the unmodified type and analyzer suites.
The Rust inputs also cover typed redirects with an unknown destination,
inherited guard cycles and a non-split ancestor between split rows.

The final differential run covers 2,540 observations and 438 tests
on optimized native, ASan/UBSan, Pilot and Wasm. The tested Wasm
module approved 4,556 sites and retained 1,249. A separate pass used
the 14 uninstrumented Wasm functions in the four-group library. Each
observation returned the expected code, length and bytes and preserved
all five read-only loans.

The [independent audit](oracle/mutation-audit.tsv) sampled 40 changes
per file, seed 1. After strengthening the cases, 437 failed and
[three](mutation-survivors.tsv) were equivalent. The table changed
during development. Its new sample tests exact-fit writes instead
of the earlier equivalent four-byte refusal. Rechecking the previous
change confirmed that no error message fits after the site word.
The final table pass compared vectors through the Wasm ABI and ran
the private K probes. Replaying its surviving changes individually
through the K tests refused each. No timeout counted as a refusal.

The lesson for the next section is to exercise the smallest complete
loan as well as a short one. A diagnostic with a fixed-width site
followed by a string has two such boundaries. The private tests also
exercise the detent rule directly because the full checker can reject
the same input earlier in table or split validation.
