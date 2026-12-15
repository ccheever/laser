# Game core port evidence

## Shared contracts

[observed] The two shared guard tests passed Pilot, native -O3 and
ASan/UBSan. The initial native join verified 7/7 Lean sites. Pure type
files without a function returned `K: expected a nonempty function or
block`. A span guard and a checked phase constructor now exercise the
types. K rejected `ConfirmAhead(through: u64, now: u64)` with
`expected one fieldless variant per line` (see lane BLOCKERS.md).
Fieldless tags and owner-relative detail rows stay in K. Nothing
verifies the payload selected by an arbitrary caller. Keep these records
inside the joined implementation. The store's Entity and the math pose
fields are local value projections. They do not port those providers.
Record declarations alone earn no behavior coverage.

[observed] The offline locked debug control first failed registration
with `error: Bun 1.3.14 is older than the pinned Bun 1.4.5`
(558 suite passes, 1 failure, 17 ignored). Prepending the installed
pinned binary fixed it. The entire rerun passed 887 including 74
doctests, with 19 ignored. This is reference evidence only.
Rustdoc warned about Sim::first_difference and private InHierarchy links.

## Baseline rule

Use the shipping Rust release with overflow checking and K -O3 with Lean
and no float contraction on this host. Compare the same addressed draws
and compact sections, validate every result before timing, retain a
second Rust run as a noise control, rotate order, exclude warmup and
report paired medians and the middle half. Collect process peak RSS and
describe ownership of input, output and scratch. A leaf timing cannot
establish an integrated simulation result or justify replacing Rust.

## Numeric roll slice

[observed] The first join passed four three-arm tests, including both
Garden cases. The native and Wasm builds each approved 14/14 Lean sites.
2,160 outputs agreed with Rust Sim.edit and World.roll_n_at across four
seeds. Four single-source mutations failed individual K tests. A clock
substitution reproduces the delayed event failure. The direct K fixture
maintains the Drawn sequence in an arena and checks allocation results.
It exercises no arbitrary game registration. The real Sim runs in the
oracle. K borrows the clock and retains no state between rolls.
