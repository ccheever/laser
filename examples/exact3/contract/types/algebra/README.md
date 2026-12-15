# Type algebra

The checker lends the type projection for one synchronous query. Integer
tags follow shared.lsrk. The K provider writes only to private output and
work buffers. The caller discards both on refusal or trap. A returned
position borrows its source through materialization of the Rust value.

| Rust module | K operations | Owner |
|---|---|---|
| held | ct_ag_hold | action admission, derive order and comparison refusal |
| bounds | ct_ag_resolve, ct_ag_depth, ct_ag_measure | resolved type projection and measured shape depth |
| ids | ct_ag_unify, ct_ag_roster, ct_ag_id | display, ID compatibility and print marks |
| tagged_enums | ct_ag_variant, ct_ag_cycles | variant construction, order, graph |
| list_maximum | ct_ag_length | bounded list proofs |
| lists | ct_ag_list | list operations, callbacks and length observations |
| enums | ct_ag_accept | finite string constraints and authored comparisons |

See coverage.csv for implementation status. Run check.sh after sourcing
the lane environment. Keep the original Rust tree unchanged.

The list proof borrows rows from the driver. Rust materializes arguments,
forwards K's inference requests and handles retry storage. K computes
lengths, minimum saturation, maximum overflow and writer admission.
`Ty::list_maximum` and `Ty::contains_list_maximum` use `ct_ag_maximum`.
`Shapes::depth` and `Shapes::bounded` use `ct_ag_depth`.
`MAX_TYPE_DEPTH` is copied from the K literal in the scratch overlay.

Run `./check.sh bench` for rotating optimized pairs and allocation
counts. Run `./check.sh audit` for the independent seeded mutations.
No floating-point results cross the interface. The literal classifier
consumes raw bits, including both zero signs, and refuses all NaNs.
The group uses the parent oracle's runner, Wasm launcher, checker
benchmark and allocation meter. Local scaffolding is 967 Rust oracle
lines, 741 Rust adapter lines, 281 Rust lines of shared input projection,
58 Rust benchmark lines, 234 Python lines, 265 K test lines and 24 shell
lines. Generated bindings and vectors are excluded.

`Ty::fmt` delegates to `ct_ag_display`, `Ty::unify` to `ct_ag_unify`
and `Ty::matches_roster` and `Ty::from_roster` to `ct_ag_roster`.
The ID emission query `Shapes::prints_id_to_string` calls `ct_ag_mark`.
Rust supplies mutex exclusion, typed values and borrowed text. K
owns the mark table prefix, full type display including Unicode
escaping, compatibility, diagnostics and operand choice. The overlay
replaces the private backing set in lib.rs with word storage.

`Shapes::enum_record_fields` and `Shapes::enum_variant_offset` read
the K layout from `ct_ag_variant`. The adapter provides a name-to-row
projection of the existing declarations. K checks cycles in enum order,
prepares the field resolution plan and requests constructor arguments.
The driver retains the shape map. The check preserves the inline
mixed-cycle test byte for byte in the replacement.
