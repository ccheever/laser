# Requests for exact-game-data

Each row names an interface owned by game/data. Paths are relative to game/store/src. The line count is the sum of the named source files at the Rust pin. Totals overlap. The store consumes the published types, text, digest, codec and refusal modules under vendor/data. The requests concern the remaining typed operations.

| Owner | Rust interface | Requested K interface | Waiting files | Lines |
|---|---|---|---|---:|
| exact-game-data | Data, Reader, Writer, DecodeError | A descriptor for a registered component with checked encode and decode into initialized row storage. Return the source position and the full refusal payload, including a failed construction. The scalar wire codec is already vendored. | component.rs, page.rs, column/codec.rs, capture.rs, staged.rs, watch.rs, paged.rs, indexed.rs | 2799 |
| exact-game-data | Shape, SavedField | A stable schema and names handle for a registered user type. Supply that handle to the existing view renderer and report the needed buffer length before rendering text and field paths. | component.rs, page.rs, watch.rs, paged.rs, paged_difference.rs | 1758 |
| exact-game-data | OrderedMap, KeyMap | A typed key and value handle with lookup, predecessor, mutable entry, swap, merge notifications and borrowed iteration. The existing GDTree accepts numeric words. Keep comparison and value lifetimes attached to the registered type. | prepared.rs, indexed.rs, indexed/bands.rs | 936 |
| exact-game-data | SortScratch | Expose comparison and swap requests for registered key handles over a caller-owned list, including retained scratch capacity and callback failures. Existing gd_sort_step covers the numeric order. | prepared.rs, staging.rs, query.rs | 1610 |
| exact-game-data | refusal::Refusal, Fragment | Deliver a K receipt through the actual web refusal channel. Keep caller locations and the wasm32 nonreturning transfer available to the store integration test. | refusal.rs, lending.rs, paged_difference.rs | 329 |
