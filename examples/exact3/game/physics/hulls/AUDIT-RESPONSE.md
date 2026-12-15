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
