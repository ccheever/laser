# Duo Lab audit response

## G1 and D6 · tag capacity

The reviewer found that treating four available bytes as enough for a five-byte tag could pass the check. In the new `test_keyboard_tag_room`, an empty keyboard list follows a 22-byte prefix. At 26 bytes the query returns −1 without starting the tag. At 27 and 28 bytes it returns the same 27 bytes and leaves spare space untouched. The weakened check reproduced a Pilot bounds trap on byte 26. Both the weakened and overstrict checks are now seeded by [the full check](oracle/mutations.json).

## D8 · error precedence

`test_unknown_before_arguments` pairs a known source with bad arguments and an unknown name with and without arguments. Reversing the checks now fails the K replay as well as the generated comparison.

## G2 · selective fallback

The session probe counts successful returns from the foreign `duo_answer` symbol for each exported query, including both errors. Metadata and activation are separate ABI operations. A scratch adapter returns the correct Rust bytes just for `keyboardRows`. The control requires the complete session to match Rust and the missing invocation to fail the check. [The session driver](oracle/session.rs) and [binding instrumentation](oracle/controls.py) run outside the timed program. This checks delegation on the observed calls. The K mutations separately test dependence on the answers.

## Scope

The [coverage ledger](coverage.csv) retains both rows at rung 2. No dependent exists in the pinned Cargo lockfile. The host still owns pointer lifetimes and foreign Value projection. The [sample](oracle/kmutate.tsv) covers the implementation. The immutable corpus has no mutation sites.
