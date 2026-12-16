# Apple snapshot group

This group owns the three snapshot paths in GROUPS.tsv. This group consumes
the same frozen types.lsrk as the other groups. Table numbers, IDs, lengths
and byte offsets use u32. Paint ranks use i64 and raw table keys use u64. Position and parent answers use signed
64-bit values with -1 for absence. A zero or maximum node ID is valid.

The names below omit the Rust prefix `exact_snapshot_` and the K prefix
`apple_snapshot_` except for revision functions, records and provider calls.
The table gives the interface plan. The ledger records the tested subset.

| Rust item | K counterpart | Owner |
|---|---|---|
| Held, create, free | AppleHeld, install, release | Consumer retains one accepted scene and drops its slabs together |
| ExactPixelRect, grid_update, pixel_rect | ApplePixelRect, scene_sparse_update, pixels | Grid owns slots and update loan, rectangle returned by value |
| apply, apply_measured | presentation, apply, install, measure | Candidate publishes after validation, invalidating both cached orders |
| header, node, parent, children | AppleRevision, AppleBranches, parent, span | Held scene lends rows until next apply |
| font, text, row, side_text | side, side_text | Scene catalogue owns typed row and UTF-8 storage |
| name, role, inert, accepts_target | name, role, scene_inert, scene_resolve_entries | Consumer owns the name until next request, other results are values |
| all, place, order, has_modal | list, place, list, has_modal | Consumer owns two lazy lists and modal membership |
| entries, error | entries, message | Ordered entries and last failure bytes belong to consumer |
| seed_base, exact_revision_wrong_base, whole | base, base, whole | Caller releases each independent revision loan |
| exact_revision_fixture | fixture | Decoder owns staging and transfers a valid revision |
| node_table_mask, title, admits_canvas | tables, mask, title, admits_canvas | K finds membership from raw keys, title borrows scene bytes |
| scroll_extent | extent | Reader lends path scratch and receives f32 words |
| visit_reorders | next, visit_reorders, visit, finish | One pending request per synchronous row and full string loan |
| observe | AppleProbe, uikit, render, view, offsets, observe, paint, hit, document, publish | Observer owns scratch until complete JSON fits the output loan |

## What runs in K

The K stage builds candidate structural rows and geometry, validates
presentation, formats refusals, retains modal roles and handles grid
changes. AppleBranches owns a sorted AppleBranch arena for the current
revision. K writes child spans, grid coordinates and a counted forest
into the same loans that back the C reader and the grid update. K selects
parents, children, preorder, place and scroll extents. It searches raw key ranges in each
table, checks BY_NODE, folds table IDs into masks and excludes RowTemplate.
The same keys and table spellings let K compute UIKit tiers. K starts
from the scene provider's core kind and focus rules, then applies row
raises, including the conditional PaintOrder and Layer-only BoxShadow. The
shared AppleHeld record controls cache lookup, the required capacity
and publication of lazy lists. K validates the physical revision loan
against the staged header and orders the root IDs before install. Entries sort by
stack order and visit ID. K computes coverage, sheet boundaries, measured
visits and deepest title selection. A tie requests structural order.
The visitor validates the whole UTF-8 loan, computes mounted geometry,
copies the emitted row and payload, and issues operation 310. Its ticket
selects the next row after completion. The caller returns a matching
completion before advancing. Failure also consumes the matching ticket.

Observation matches the AppleHeld scene handle, roots and revision
identity against the typed header. It derives a separate preorder without
changing either cache. AppleProbe carries four borrowed spans plus raw
effect, clip, slop and paint fields. K resolves labels in an arena from
authored labels or live content. It applies native interaction flags,
parses offsets with the vendored base reader and stably sorts
siblings by paint rank. It filters accessibility and streams each frame
and clip probe and hit directly into a byte arena before copying it. A short destination stays unchanged.
The adapter lends the generated Sides JSON as one field.

## Remaining Rust

Rust still owns the typed scene, provider validation and diagnostics,
fixture deserialization, whole revision production, drawing update,
side records and string storage, title bytes, the catalogue and the
independent C name accessor, raw effect fields, target eligibility,
the canvas link symbol and final pointers. It backs the retained arrays
and performs the foreign callback. Rust Visit supplies all ordered keys and
table metadata on each install. The observation adapter supplies the
resolved scene.role and spells the UIKit tier ordinal K returns. Rust serializes generated
Sides with serde_json. The native entry still depends on the K stage
succeeding for every Rust-accepted scene. A single ABI loan has a u32
length and the observation writer caps capacity at that boundary.
K does not replace the whole opaque consumer. The private order_ready and
all_ready booleans mirror AppleHeld for the unchanged Rust assertions.
The original observation expects valid JSON. The K offsets function
also returns a status on malformed input. Neither source row is complete.

## Reproduce

Use a checkout with the Apple shared files, scene and base providers.
Set LASER, LASER_LEAN_CHECK, K_PIN and EXACT3_PIN to the pinned tools and
revisions. Set RUST_TREE to a local Exact3 source checkout for the Rust
comparisons. EXACT3_BASE is a fallback. CARGO_TARGET_DIR and LASER_CACHE_DIR
are optional. The gate uses the local Cargo cache in offline mode.
Run `./check.sh all` for the default, native and benchmark commands.
The default gate runs 26 live seeded faults including M1 through M9 and
checks the recorded sweep hashes separately. It does not repeat kmutate.
Run `./check.sh faults` for those live faults alone.

Each Rust profile also compares table membership and UIKit tier
selection for every generated side table, including a non-node key
space, absent keys and both focus states.
The default gate compares the stock and adapted tests of exact-apple-session
and exact-apple-origin by name, keeps both stock contract failures
visible, compares the stock and adapted traces, runs one million generated
cases each for offsets, extents, pixel rectangles and observed frames,
adds 62,501 large integer rounding cases,
and checks native O3, ASan/UBSan, Pilot, Wasm and focused faults. A matched red suite still leaves rung 3 open.

Run `./check.sh native` for all eight original snapshot tests, the lazy
title and session tests, and exact-apple-images' reorder ABI. This uses
exact_native, exact_typography and exact_scene_admission. The Apple root
check separately pairs the snapshot and gesture K adapters. The group
check alone uses the original gesture consumer. Run `./check.sh build`
for the release archives without an Exact3 source tree, `./check.sh bench` for paired place lookup
samples and `./check.sh mutate branches` to refresh one seed-1 sample.
The default gate verifies per-file digests and compiler pins in oracle/sweeps.json.
Historical entries keep their original revision and input digest. The
manifest distinguishes previous samples from current trials. Every
surviving trial must match an explanation in mutation-survivors.tsv.
See [the audit response](AUDIT-RESPONSE.md) for the changed cases.
Use `./check.sh adapter` for reduced 4,096-input iterations. All staging
is under the caller's target directory. The lead receives both archive
paths through APPLE_LIBRARIES when set.

The check stages types.lsrk unchanged beside imports from shared/revisions,
shared/reorder and shared/hooks. The local row helper imports the canonical
AppleReorderRow. oracle/program.py lists the fixed order for private scene
helpers and group bodies. The check compares every vendored source with
the current provider before building.


## Scaffolding and evidence

Physical line counts exclude generated bindings and copied providers.
None of these lines count toward Rust coverage.

| Files under oracle | Lines | Purpose |
|---|---:|---|
| adapter.rs, adapter/catalogue.rs, adapter/document.rs, adapter/held.rs, adapter/visit.rs, adapter/wrong.rs, observe_inputs.rs, projection.rs | 287 | ABI, staging, projection and typed side loans |
| vectors.rs, catalogue.rs, document.rs, native.rs, offsets.rs, bench.rs, floats.rs, overflow.rs, fallback.rs, points.rs | 674 | Harvest, comparison, negative controls and timing |
| overlay.py | 83 | Install the adapter in scratch only |
| Other Python scripts | 1233 | Stage sources, derive cases, run suites and seed faults |
| private.lsrk | 280 | Check private state, invalid loans and resource limits |
| audit/*.lsrk, catalogue.lsrk | 280 | Audit and raw catalogue cases |

[Default evidence](evidence.json) includes both pin identities, the Lean
counts, compared Cargo outcomes, native and Wasm counts and focused
mutations. [Native evidence](native-evidence.json) gives the separate
profile and image test. [The mutation log](oracle/mutations.tsv) lists
the seed-1 sample per file. [The benchmark](oracle/bench.csv) records
the paired raw samples. The timing excludes scene construction.
