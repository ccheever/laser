# Rust emitter lets rustc reject a checked program: a byte view live across list growth

**Status:** Open
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-23

The checker accepts, and Pilot passes, a test that takes `bs[0].view()` of a
`List<bytes>` element and then pushes onto the list while the view is live
(`crates/laser-native/src/tests.rs`, `VIEW_ACROSS_REALLOCATION`). The C
emitter runs it correctly now that byte literals are static. The Rust
emitter lowers the view as a borrow of the element and the push as a
mutable borrow of the list, so rustc rejects the emitted program with
E0502 and `laser test --target native --emitter rust` reports the rustc
error instead of a Laser verdict. Either the lowering should refuse the
program with `E_UNSUPPORTED` (a view of a value-list element live across a
mutation of the list), or the view should be lowered in a form rustc
accepts (a copied view, or an index-and-length pair resolved on use).
Found by the review of LLP 0007 P51; the regression test is C-only until
this is decided.

Reproduce: `laser test <pkg> --target native --emitter rust` on the test
body in `VIEW_ACROSS_REALLOCATION`.
