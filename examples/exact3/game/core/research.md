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

## Addressed chance

[observed] The widened join passed seven three-arm tests and rejected
14 single edits. Lean approved all 24 library sites on each target.
The comparison covers 2,160 garden addresses, 16,384 seeded addresses
and the id. It checks both key words, every result and the status on
native64 and wasm32. Native K also agrees with Rust str validation on
131,072 two-byte name and purpose inputs. The oracle uses the stock
RollKey implementations and supplies the returned words back to the
public World method as a custom RollKey. Invalid strings have no Rust
str equivalent. K rejects the purpose first, then a selected text key.
The id is pinned to the literal hash and checked against both providers.

[observed] Local dependency `base/fnv.lsrk` implements exact-game-data's
fnv1a. Its byte loop and the mix are adapted from examples/game/digest.lsrk.
`base/utf8.lsrk` validates K input in place. The join avoids crossing a
module boundary with a record. External code calls a checked export
through the generated binding. The fixture injects the bad tick only
in tests. No production Rust is linked into the K library.

[observed] In [the first chance sample](oracle/base/roll.csv) one million
numeric calls with purpose growth took median 11.691 ms in World.roll_n_at
and 7.897 ms via the generated K binding. Paired change −32.44% (quartiles
−32.81%, −32.15%). Repeat Rust −0.02%. All median process peaks were
2,304 KiB. No per-draw heap storage. This measures a specialized K entry
with the purpose literal in its body against the public Rust method.
Inlining, constant propagation, ABI costs and World access may differ.
The measurements include neither simulation setup time nor a full game.
They do not establish replacement parity.
