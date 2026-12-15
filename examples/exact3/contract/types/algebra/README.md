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
