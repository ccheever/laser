# exact-num port study

[observed] The first slice accepted the same grammar as Rust on 10,000
seeded strings. One K test passed all three arms. Removing uppercase E
failed all three. One Lean site approved, none residual. The one-pass
grammar borrows bytes and allocates nothing. It assumes no valid CSS
number contains a non-ASCII byte. Measure parsing and printing together
once the interface is complete.

[observed] Original workspace command `cargo test --release -p exact-num
--offline --locked` failed before compilation.

```
error: failed to get `ibex-bc` as a dependency of package `exact-js-ibex v0.1.0`
unable to update https://github.com/expo/ibex3?branch=main#d0d501f0
can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)
```

The isolated workspace in oracle/stock.sh keeps the package manifest,
links the original sources and copies the workspace settings. All 17
tests passed. No fetch needed. Initial driver builds hit
`ar: illegal option -- D`, `requires panic strategy abort`, then
`Unknown attribute kind (105)` reading LLVM 23 bitcode in Apple's
LLVM 21. Compile emitted C with contraction disabled, archive via
llvm-ar and match the Rust release profile including ThinLTO.

[observed] Parser checkpoint. The reader from examples/decimal needed
only local names and a private entry. The pin puts parsing in lib.rs.
720,318 strings matched both widths on native64 and Wasm32, including
all original seeds and loop counts. The 11 direct tests passed three
arms and the first ten mutations failed. 20,000 additional CSS tuples
and 20,000 basis-point inputs matched natively. Lean approved 124/216
sites in the library. The slow reader's two fixed limb arrays avoid
allocation. Output cursors count required bytes even after refusal.
Partial bytes past the old cursor have no meaning on failure. Initial
mutation script quoting produced a Python SyntaxError on line 13.
Correcting the quotes allowed all ten checks to run.

[observed] Date conversion and names match optimized Rust over 801,005
days and all 19 strings. Negative remainders need an explicit correction.
The upper 719,468 day values use release wrapping for the epoch shift.
Checked debug Rust would panic there. No date allocation.

[observed] The five number layouts passed 876,692 records, including
the original random bits and everyday loops plus 49 longer fixed cases.
80 derived and custom debug strings matched on native. The test build
also passed 17 direct tests. Dragon uses the reader's limb operations
for every shortest output. The Rust integer and u128 shortcuts are
absent. Fixed output cancels powers of two before scaling and appends
any exact zero suffix directly. An oversize request still reports its
full u64 length. These representation choices avoid a growing vector
but put more work on the stack. No proof of optimality or rounding.

[observed] JavaScript shares the Dragon stopping decision. The pin
tries adjacent strings and reparses them to detect an even tie.
At the decision in K both interval tests and the exact doubled
remainder are still available. Selecting even at a two-sided midpoint
from digit 16 reproduces all 17 original examples and 20,000 seeded
random bit patterns and quarter integers, fresh and appended, on both
targets. The direct tests passed all three arms.

[observed] All built-in piece implementations share an explicit tag
and payload boundary. The pinned integer and float loops added 220,609
cases to the replay. Template examples include a second append after
borrowing, Unicode and brace escapes. The extra 30,000 native writes
cover fresh and appended output with short, exact and spare capacity.
All 65,536 two-byte strings went through both string and template
validation. Two helpers in utf8.lsrk validate slices and existing
prefixes locally. No missing workspace or external dependencies.

## Measurement plan

Use native64 release builds for the parser alone, JavaScript append
alone and parse through append on the same fixed list of valid strings,
including negative zero, extremes, a midpoint and ordinary short values.
Both sides reuse a 64-byte destination, check results and fold every
byte or bit into a checksum. Warm each arm, rotate K, Rust and a second
Rust control through all six orders twice. Report raw elapsed nanoseconds
and the median paired change with ranks 3 and 10 of 12 as a descriptive
range. Count allocations and peak additional live bytes separately.
This is one baseline on a shared host. No tuning or adoption decision.
