# Apple snapshot group

This group owns the three snapshot paths in GROUPS.tsv. This group consumes
the same frozen types.lsrk as the other groups. Table numbers, IDs, ranks,
lengths and byte offsets use u32. Position and parent answers use signed
64-bit values with -1 for absence. A zero or maximum node ID is valid.

The names below omit the Rust prefix `exact_snapshot_` and the K prefix
`apple_snapshot_` except for revision functions, records and provider calls.
The table gives the interface plan. The ledger records the tested subset.

| Rust item | K counterpart | Owner |
|---|---|---|
| Held, create, free | AppleHeld, install, release | Consumer retains one accepted scene and drops its slabs together |
| ExactPixelRect, grid_update, pixel_rect | ApplePixelRect, scene_sparse_update, scene_sparse_frame | Grid owns slots and update loan, rectangle returned by value |
| apply, apply_measured | presentation, apply, install, measure | Candidate publishes after validation, invalidating both cached orders |
| header, node, parent, children | AppleRevision, index, parent, children | Held scene lends rows until next apply |
| font, text, row, side_text | side, side_text | Scene catalogue owns typed row and UTF-8 storage |
| name, role, inert, accepts_target | name, role, scene_inert, scene_resolve_entries | Consumer owns the name until next request, other results are values |
| all, place, order, has_modal | walk, place, walk, modal | Consumer owns two lazy lists and modal membership |
| entries, error | entries, error | Ordered entries and last failure bytes belong to consumer |
| seed_base, exact_revision_wrong_base, whole | base, base, whole | Caller releases each independent revision loan |
| exact_revision_fixture | fixture | Decoder owns staging and transfers a valid revision |
| node_table_mask, title, admits_canvas | mask, title, admits_canvas | Catalogue supplies eligibility, title borrows scene bytes |
| scroll_extent | extent | Reader lends path scratch and receives f32 words |
| visit_reorders | visit_reorders, visit | One pending request per synchronous row and full string loan |
| observe | observe, hit, accessible, publish | Observer owns scratch until complete JSON fits the output loan |

The table describes intended boundaries. See coverage.csv for implemented
portions. Typed scene storage, side catalogue and platform calls still
in Rust are tracked separately from K algorithm evidence.

## Reproduce

Run `./check.sh` here with the lane environment. Set RUST_TREE to the
pinned workspace when running outside a lane. The script prepares a
disposable Cargo workspace in CARGO_TARGET_DIR, checks the unchanged
gestures-enabled snapshot suite, and recreates each trace before and
after installing the adapter. It then exercises the same K on the
optimized, sanitizer, Pilot and Wasm backends and challenges 13 faults.
Use `./check.sh build` for the K library alone and `./check.sh mutate`
for the longer per-file seed sample. The root script also links the
snapshot adapter into the same process as the lead adapter.

The harness has 515 Python lines and 271 Rust lines including the
107-line adapter, 15-line observation bridge and shared 22-line
projection. These, the 86 K test lines and the 246 data rows are
scaffolding. The six local implementation files total 328 K lines.
The vendored providers are excluded from this tally.

The visitor imports AppleReorderRow directly from ../types.lsrk through
a by-value call into row.lsrk. Neither module copies the declaration.
Both imported modules and the consuming source are staged in scratch.
An external visitor supplies geometry in its own row. A scene visitor
receives mounted geometry for a slot and first_y for an insertion point.
Text remains borrowed for the callback.

## Native and admission configuration

Run `./check.sh native` here to build the native, typography and scene
admission configuration with gestures enabled. This has its own scratch
workspace and Cargo output. The two runs select the same eleven unchanged
tests, including the populated reorder visitor and the lazy title test.
The flags and names are in [native evidence](native-evidence.json).
The foreign visitor emits its own rows and bypasses the snapshot store.
The root check adds the K gesture and motion implementation here. The
native profile tests the foreign visitor, the session snapshot and the
independent image ABI. It removes each side of the live visitor in turn
to verify that the existing assertions observe both calls. The image
schema inserts Image at ordinal 6 in both the kind and role tables.
Admission and modal classification use a K translation for this schema.
The original numeric fields in published rows remain unchanged.
