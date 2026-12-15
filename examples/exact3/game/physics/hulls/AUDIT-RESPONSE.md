# Hull audit response

## F8 · Last axis wins ties

`test_z_axis_order` checks Z below, at and above the maximum of the
other two absolute components. The (1, 1, 1) tie selects axis 2, matching
the last maximum in Rust. The `z-tie` edit changes the comparison to
strict greater-than.

`test_coplanar_work` also builds the reviewer's nine-point fixture with
eight exact binary-fraction points on x + y + z = 1. It checks success,
four vertices, four faces and the work counts (84, 623, 214, 20).
The wrong tie order takes 22 turns and is observable even when the
published geometry agrees.

## Reproduction

Run `./check.sh` for the adapter, three-arm and Wasm checks, seeded
edits, work law and Cairn. All three K operations must run. Skipping
`hu_build` must change the result or stop the observer. The original
world_sources.rs exercises 2D dependencies and makes no hull calls.
The check separately runs the ignored work law. Physics 3D supplies
the final seal. The standalone command `./check.sh k-only` needs no
Rust checkout. See evidence.json and oracle/km.tsv for results.

## Second audit C and D · Face capacity and outline turns

The observer takes 34 and 35 points from the same seeded sphere. It
decodes the 64 faces returned by Rust for the first input and checks
the exact capacity error on face 65 for the second. Both are now in
oracle/vectors.txt. The K replay compares every accepted face and
requires code 5 on overflow. The face-cap edit raises the bound to 65.
The three-arm check allows 200 million Pilot fuel units per test.

In test_turn_threshold the ordered XY points are (0, 0), (1, 0) and
(1, h). The cross product is exactly h. The test uses 1e-12 and its
binary64 neighbors. The outline rejects the lower value and equality
and keeps the next higher value. The turn-equality edit changes the
strict comparison. All three default substitutions remain observable.

## Shared math

The vendored integral and roots files already match snapshot 006.
The check compares them with the published snapshots in the checkout
and reports each match. A detached crate carries the corresponding
SHA-256 digests in oracle/base.json. A one-byte change in a scratch
copy of roots.lsrk failed the check before compilation.
