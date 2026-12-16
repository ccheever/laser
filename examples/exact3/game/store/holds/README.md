# Holds, guards and fallback refusals

Run `./check.sh` with the pinned environment, `RUST_TREE` pointing at
Exact3, and writable Cargo and Laser caches. The lead's combined runner
uses `./check.sh --joined REPORT`. See [coverage](coverage.csv) for which
parts of this interface have been demonstrated. Entries below include
planned work. Frozen declarations come from [types](../types.lsrk).

| Rust interface | K interface | State and effects |
| --- | --- | --- |
| At | u32 token (GsHold.at, GsConflict.at) | Host retains the static Location and supplies its display bytes |
| ROWS, TERMS, FILTERS, COVERED | GS_NONE, GS_TERMS, GS_FILTERS, GS_NONE | No entity or live guard uses the sentinel as its index |
| Shape, ALL, of, push, terms | GsShape, gs_shape_push, gs_shape_term | K packs fallback and exclusion bits. Store retains the ordered column identities and fallback pointers |
| Shape::matches, disjoint | gs_shape_matches, gs_shape_next, gs_shape_disjoint | K orders the probes and checks presence. Column owner lends the current page words |
| Hold, lends | GsHold, gs_lends | GsHolds owns term and stack arenas. Slot IDs stay stable through non-tail release |
| Conflict, via | GsConflict, gs_hold_conflict | K decides which slot, query, whole and write flags. Host resolves the source column token |
| Holds::default, acquire, release, is_empty, writer | GsHolds, gs_acquire, gs_resume, gs_release, gs_empty, gs_writer over gs_holds_acquire, gs_scan, gs_holds_release, gs_holds_writer | K publishes or rolls back the pending suffix, retires released tops and finds the newest writer |
| Ref::new, Deref<Target=C>, Debug, Drop | GsGuard, gs_guard_new, gs_guard_read, gs_guard_debug, gs_guard_drop | Guard holds both columns until drop. Resolve the live row for each read. Release the extra hold first |
| Mut::new, mark, Deref<Target=C>, DerefMut, Debug, Drop | GsGuard, gs_guard_new, gs_guard_mark, gs_guard_read, gs_guard_write, gs_guard_debug, gs_guard_drop, gs_guard_action | Guard owns first-write state. Column owner prepares, watches and supplies a typed address. A covered token belongs to the query |
| Mut::set_if_neq | gs_mut_set_if_neq | C supplies PartialEq::ne. K decides whether to request assignment |
| Door::{Row,Query,Whole,Own,Empty}, Row, SAY, CODES, through | gs_through, gs_say, gs_through_text, gs_through_bytes | K selects six codes, formats advice and emits game/data receipt bytes. Caller lends output and raises the refusal |

Rust owns the concrete component, formatting and comparison implementations,
pointer provenance, the actual language references and unwinding. The
adapter must keep a live hold around every row loan and publish a cached
address only after successful preparation. The Rust test sources stay intact.

Initial group scaffolding in oracle/ comprises 28 lines of Rust observations,
a 11-line Python overlay and a K replay. Shared scaffolding lives in
[the lead's oracle](../oracle). None counts toward coverage.
