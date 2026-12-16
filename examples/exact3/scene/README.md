# Scene in Laser K

This is the interface plan for the pinned exact-scene package, including
the image catalogue. Of 46 reference files, seven have complete counterparts,
six test files are replayed, 16 are partial and 17 are untouched.
No file has earned rung 3. Check [coverage.csv](coverage.csv) for implemented
parts. Rust remains the shipping owner for all 33 dependants. The Rust
oracle under oracle/ is test scaffolding only.

## Interface and ownership

Each comma-separated method maps individually to the given K prefix
followed by its Rust spelling. Generated families range over every
catalogue and enabled extension in scene/tables. Each record maps all
its declared fields by name, including native fields. Record references,
iterators and optional slices use checked indices and ranges in the
named owner's storage. Zero is absence only for nonzero identities.
Expected failures return status with the offending key or offset.
A trap discards the unpublished call and leaves its charge unknown.

| Rust | K target | State and publication |
|---|---|---|
| Header::table_bit, Node::key, Entry::modal_group_id, Entry::stack | scene_table_bit, scene_node_key, scene_modal_group_id, scene_stack | Value only |
| Entry::BACK_GUARDED, back_guarded, stack_order, with_back_guarded | SCENE_BACK_GUARDED, scene_ + method | Entry owns order bits |
| Item, Tables, Tables::of | SceneItem, SceneTables, scene_tables_of | Producer owns roots and preorder, decoder publishes checked rows |
| Rows, Sides::remove_nodes | SceneRows, scene_remove_nodes | Sides owns ordered keys and string bytes |
| Side::{TABLE,BY_NODE,key,validate,validate_text,text,set_text,rows,rows_mut,of,of_mut}, Visit::side, each_side | scene_side_ + member, scene_visit_side, scene_each_side | Catalogue dispatch, Revision owns packed arrays and Sides owns decoded rows |
| Revision::presentable, presentable_with_canvas, array, size, raising | scene_revision_ + method | Revision owns array extents and masks, reader borrows |
| Producer::new, session, generation, snapshot, restart_generation, based, acknowledged_revision, acknowledged_tables | scene_producer_ + method | SceneProducer owns identity, sequence and walked snapshot |
| Producer::walked, walked_from, next, take, offer, acknowledge, refused, effect_revision | scene_producer_ + method | One pending walk, one outbox, take transfers the wire once, matching ack promotes the base, refusal releases all three slots |
| Producer::publish_projected_delta, publish_delta_with, publish_delta_in_place, publish_delta, take_acknowledged_tables, restore_acknowledged_tables | scene_producer_ + method | Projection owner lends or transfers tables. Apply precedes installation and publication |
| Snapshot::apply, advance_drawing, header, copied_side_rows, has_authored_inert, has_covered, covered_entry_roots | scene_snapshot_ + member | SceneSnapshot validates before replacing links, entries, rows and header |
| Snapshot::item, roots, parent, row, rows, entries, tables, role, tier, name, content_name, entry | scene_snapshot_ + method | Borrow applied state. Returned materializations belong to reader |
| Snapshot::inert, counted_inert, navigation_covered, cover_roots, authored_inert, reading_order, reading_order_visiting, all_reading_order, document_title | scene_snapshot_ + method | Snapshot owns coverage. Traversal owns stack and charges visits |
| Offset, Snapshot::window_frame, text_baseline, scroll_clip, takes_input, paint_order, hit, resolve, accepts_target, require_literal_colours, field_accepts_submit | SceneOffset, scene_snapshot_ + method | Caller lends offsets, snapshot reads target identity and geometry |
| pixel_grid::PixelGrid::{update,frame} | ScenePixelGrid, scene_update, scene_frame | Grid owns origins, scale, invalidation stack and changed list |
| PresentedStack::{route,visits,roots} | ScenePresentedStack | Router lends ordered visits and retained roots, selected index owns positions |
| row_pairs::{SHAPE_FLAGS,PairFn,collect_from_revision,collect_indexed} | SCENE_SHAPE_FLAGS, scene_pair, scene_collect_from_revision, scene_collect_indexed | Pairing pass owns temporary indices, revision receives replacements |
| reorder_payload::{REORDER_DROP_MAX_PAYLOAD_BYTES,ReorderDropPayload,parse_reorder_drop_payload} | SCENE_REORDER_DROP_MAX_PAYLOAD_BYTES, SceneReorderDropPayload, scene_parse_reorder_drop_payload | K stages decoded bytes and publishes four spans only on success |
| Facts, Role::authored | SceneFacts, scene_authored | Walk owns counters, role parser borrows validated UTF-8 |
| ImageStyle::for_image | scene_for_image | Optional value with copied palette |
| text::{AxisOffer,Markup,MarkupAtoms,Paragraph,Measurement,TextRun,ResolvedStyle,WhiteSpace}, TextRun::new, StyledPlatform::measure, DialogAction | Scene + type, scene_text_run, scene_measure, SceneDialogAction | Schema owns definitions, request owns ranges, platform supplies metrics |
| FieldLayout, RecordLayout, focus_record_layouts::*, all record LAYOUT_SIZE, LAYOUT_ALIGN, OFFSET_*, LAYOUT_PADDING, Header::LENT_EXTENT | SceneFieldLayout, SceneRecordLayout, SCENE_ + qualified constant | Layout builder owns names, field extents and padding spans |
| exgl::{ExglGlyph,ExglRun,ExglLine,ExglDocument,encode_v1,encode_v2,encode_v3,encode_base64,decode_raw,decode_base64} | Scene + type, scene_exgl_ + method | Document owns text, runs, lines, glyphs. Codec owns staging |
| shadow::{ShadowLayer,encode_bytes,encode_base64_wire,decode_bytes,decode_base64_wire} | SceneShadowLayer, scene_shadow_ + method | Codec owns checked layer sequence and wire output |
| motion::{press_flag::*,anim_flag::*,WireEasing,WireStop,WireAnim,encode_wire,decode_wire,encode_base64_wire,decode_base64_wire} | SCENE_MOTION_ + flag, Scene + type, scene_motion_ + method | Codec owns animations, names, stops and wire bytes |
| All generated records including Revision, Sides and extensions, their fields and new constructors | Scene + name, scene_ + record + _new | Schema declares row order and fixed widths, owner stores values |
| Tier, Role, Kind, Host, Phase, Presentation, Observed, Array, Table, NativeEvent, ScopeScheme, ScopeAccent, ColourRole, Kernel* enums and variants, SPELLINGS, of, name, named | Scene + enum, SCENE_ + qualified variant or constant, scene_ + enum + method | Catalogue owns immutable numeric and spelling tables |
| SCHEMA, UIKIT_HEADING_PROPERTY, ROLE_ALIASES, flag::*, state::*, all other generated constants | SCENE_ + qualified constant | Catalogue ROM |
| Kind::{role,flags,decorative_when_unnamed,drawn_by_role,tier,presented}, Role::{from_content,takes_name,control,contains,presented}, Presentation::from_kernel, Sides::tier, ColourRoles::{roles,refusal} | scene_ + type + method | Catalogue projects values, Sides owns tier-raising facts |
| kind_of_schema, kind_of_name, native_command, field_capitalization, field_content, field_keyboard, field_returnkey, uikit_style | scene_ + function | Catalogue owns lookup |
| C_HEADER, SWIFT and TYPOGRAPHY_, NATIVE_, NATIVE_IMAGES_, VECTORS_, VECTORS_TYPOGRAPHY_, VECTORS_NATIVE_ variants, ACCESSIBILITY_SWIFT, SYMBOL_INK_SWIFT | SCENE_ + constant | Build owns C and Swift artifacts |
| ADMISSION_HEADERS, VECTORS_HEADERS, VECTORS_ADMISSION_HEADERS, TIER2_HEADERS, TIER2_IMAGES_HEADERS, TIER2_VECTORS_HEADERS, EXGL_SWIFT, SHADOW_SWIFT, MOTION_SWIFT, EXGL_KOTLIN, SHADOW_KOTLIN, Android reader exports | SCENE_ + constant | Build owns variant selection and emitted readers |
| native_build::generate, vector_build::{select,headers}, codegen_layout::{Field,Layout,Layout::rust,records,rust_catalogue}, codegen_{exgl,kotlin,motion,shadow}::generate | scene_ + module + function, SceneField, SceneLayout | Build owns table parsing and output staging, host provides files |

## What runs today

The table above names the intended interface, including the items awaiting
a portable owner or generated catalogue. The following are the actual
entry points where the prototype uses a different representation.

| Operation | Implemented interface and ownership |
|---|---|
| Check a publication | `scene_publication` reads held and proposed headers, roots, table spellings and removals. It checks revision order, reports exact Rust diagnostics and identifies drawing and empty changes. `scene_membership` stages a sorted removal map, checks held generations and returns node IDs in order. Rust lends generation values from the held map and still commits the full transaction. |
| Count covered-page visits | `scene_visit` walks ordered box runs in the authored-inert test. K derives the covered entry, counts visits before pruning and checks the first hit in reverse paint order. The fixtures have integral coordinates, no scroll or clip and depth at most three. |
| Apply a core change | `scene_apply` consumes a packet, an immutable held node array and a text arena. K checks and stages the next arrays. Publish both on status zero, discard both otherwise. A short loan returns 25. An unsupported side removal returns 26. |
| Read a target | `scene_item` and `scene_resolve` read published slots. `scene_resolve_entries` additionally consumes navigation coverage and modal effects. Refusals identify cause, without Rust message formatting. |
| Tier and affected nodes | `scene_tier` reads kind, flags, host and paint, clip and order facts. `scene_raising` emits IDs in table order, upserts before removals. |
| Pair list rows | `scene_collect_from_revision` and `scene_collect_pairs` handle core and image catalogues. Indexed lookup suspends with -2 and a requested node. Resume with the ordered completion prefix or discard it to cancel. A mismatched response returns -3. One match owns each slot. K checks preorder and the 512-node limit before comparing parent and leaf sequences. |
| Authored roles | `scene_authored` distinguishes absence, unknown role and invalid UTF-8. `scene_role_error` emits the diagnostic for an unknown role. |
| EXGL | `scene_encode_exgl`, `scene_decode_exgl`, `scene_decode_exgl64` and vendored `base_encode64` handle versions 1 to 3. A zero document version carries diagnostic text. |
| Shadow and motion | `scene_encode_shadow`, `scene_decode_shadow`, `scene_motion` and `scene_effect_wire` convert between flat documents, binary and Base64. A negative length of -1 means short storage. Other negative values encode an error string length as `-2 - result`. |
| Text measurement | `scene_measure_request` owns the no_std request ticket. Hosted requests use `scene_measure_rich` and the vendored ScMeasure records. The two paths share cancellation and completion. The platform borrows the ordered UTF-8 and font-size packet. `scene_measure_complete` releases the ticket on cancellation or publishes width, height and baseline on success. |
| Schema projection | `scene_layout` computes field placement, extent, stride and padding. `scene_layout_record` and `scene_layout_field` check spans. `scene_vector_select` selects row handles, versions and typography suffixes. `scene_native_trait` reads the pinned command and field vocabularies. |

The K generators take typed projections of parsed schema values. The
general build script, JSON ingestion, complete side catalogue and Android
reader generation still depend on Rust. The following functions write
a caller-owned byte buffer. Retry with more space on -1 and discard the
output on other negative status codes.

| Source function | K entry point and output |
|---|---|
| codegen_layout.rs records, Layout::rust, rust_catalogue | `scene_emit_layout` places one declaration against prior extents. Metadata includes the boundary between the declaration and its catalogue entry. On -3 the last metadata word gives the byte length of the field diagnostic. |
| codegen_exgl.rs generate | `scene_generate_exgl` validates the typed spec and emits Rust, Swift or Kotlin. |
| codegen_motion.rs generate | `scene_generate_motion` emits Rust and Swift, including the computed field masks. |
| codegen_shadow.rs generate | `scene_generate_shadow` emits Rust, Swift or Kotlin. |
| native_build.rs generate | `scene_generate_native` orders events, validates wire uniqueness, splits aliases and emits Rust and Swift for the schema's identifier vocabulary. |
| vector_build.rs select and headers | `scene_vector_select` returns the projection described below. `scene_feature_tables` handles the table-index fixtures. |

The snapshot input has a 56-byte header followed by 20-byte node updates,
12-byte removals, child IDs, 12-byte Text rows and UTF-8. Header order is
session, revision, base (u64), then schema, generation, whole, roots,
nodes, removals, children and Text counts (u32). A node update holds ID,
generation, flags, child offset and count. The output has eight header
words and eight words per node as listed in read.lsrk. The caller supplies
disjoint storage and must keep the published arrays together. Only the
core projection is supported. Geometry, kinds, rich sides and sparse
identity maps still require the full Rust snapshot.

All wire document scalars use little-endian u32 slots, including float
bits. Text has a byte count and raw bytes. The field orders in
oracle/exgl.rs and oracle/wire.rs document the flat formats. K validates
input and owns the output prefix. The caller retains capacity, discards
unpublished work after a trap and releases buffers after their last loan.
The producer protocol uses nonzero table identities. It tracks transfers of
the acknowledged base, projected retries, acknowledgements and effects.
The Rust producer still owns real table diffs and projected installation.
A caller of the protocol cannot infer that the walked snapshot was applied.

## Replay

Run from this directory with LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR,
LASER_CACHE_DIR and RUST_TREE set. RUST_TREE points to the pinned workspace
containing scene/. Export K_PIN or LASER_PIN and EXACT3_PIN from the environment
used to build the tools. The driver records the compiler hash and the Rust
version from the pinned workspace. Use a build directory outside the Rust source tree.

```bash
./check.sh build   # K only, also works without RUST_TREE
./check.sh
```

The check regenerates fixtures under `$CARGO_TARGET_DIR/scene-check`, builds the
stock Rust rlibs offline, joins the K sources in oracle/join.py order,
runs the three-arm replay, verifies both targets with Lean and runs the
native comparison, Wasm and mutations. Finally it installs forwarding
bodies in a scratch copy of the Rust tree and runs exact-scene, exact-scene-images and
exact-painted tests. A second scratch tree runs the same suites against stock
Rust. Any difference in outcomes by test name, a build failure or a missing
binding fails the check. Matching stock failures stay visible with their
original status in evidence. They confer no integrated credit. Logs are named
in [evidence.json](evidence.json) and live in scratch. The separate
`./check.sh bench` path prints one table-mask workload and leaves check
evidence alone.

The adapter redirects the reorder parser, image styles, roles, Node key,
runtime table masks, core tier reads, sparse pixel grid, native stack
selection, retained navigation, native inert queries, publication and
generation checks and all three row-pair paths. In the scratch build both scene
packages use K layout, vector, native and wire generators. The adapter
retains generated Rust type declarations, replaces generated codec
implementations with ABI calls and converts results back to Rust types.
It maps K diagnostics to static strings from the same K literals.
The host still supplies parsed JSON, platform measurements and storage.
The remaining applied snapshot, producer, generated trait methods and
full reader have no complete integrated bypass. The original test bodies stay
in place. The join avoids hash collisions by comparing shapes directly.
The indexed path replays earlier decisions on each completion and can
cost more than Rust. It never issues the same request twice on resume.
Each catalogue has five measured fixtures. The matcher caches the
preorder shape of each leaving row in the adapter's scratch space.
Linear candidate searches and shifts in the sorted
entry relations can still take quadratic work. Those rows are partial.
The const mask entry point remains Rust.

The scaffold is excluded from coverage. There are 5,143 lines directly
under oracle/ including the recorders, K replay driver and check scripts,
1,098 under oracle/adapter/ and 15 in check.sh. The vendored base files
are unchanged from snapshot 007, recorded in vendor/base/SNAPSHOT. The exact-schema
payload declarations are pinned in vendor/schema/SNAPSHOT.
The original pixel tests remain as additional checks. All three original
Rust fixtures now feed the three-arm replay via oracle/placements.rs.

## Pixel slots

The grid consumes validated snapshot slots. Slot 0 is the virtual root,
and children and roots use last-child and previous-sibling links. The
first slot of the grid holds scale, 0, 0 and later slots hold presence,
x, y. K alone mutates that state. The caller supplies three f64 words
per slot, stack space for max(slot count, dirty count) u32 values and
one changed cell per non-root slot. A short loan returns u32::MAX
before writes. The higher-level scene_sparse_update maps arbitrary IDs
to slots in K using the roots and child lists of a validated scene.
Supply one key and three link words per slot, two coordinates per slot
and one extra seed word per dirty ID. Keep keys and grid together.
Publish the staging copy only on success. A capacity refusal can retry
from the held state. scene_sparse_frame resolves the optional parent
using the same keys. Initialize keys and the grid to zero. K sets keys[0]
to the exclusive end of the sorted range starting at index 1. Slot
numbers may move across updates. Keep IDs across updates.
A direct lookup on an unindexed raw loan with keys[0] zero still scans
it. The first update indexes that loan before processing removals.

K compacts retained origins and appends missing snapshot IDs. When keys
are added, an in-place heap sort moves the origin triples with them.
Frame queries binary-search the published keys. A sparse update still
reads the whole supplied forest, even for one change. The adapter lends
buffers and flattens the original snapshot on each call.

For native router selection, retain the visits and roots while the index
is live. Pass zeroed or reusable caller storage to scene_positions. Its
return value is the Rust count of inserted visits or u64::MAX on a short loan or
order overflow. The caller passes the resulting immutable slots with
the same visits to scene_present. Its low word is order and its high
word is the presented route. Missing selections preserve both words.
A linear match with order at least 2^31 returns u32::MAX-1 in the low word
and a positive comparison count. The adapter returns the Rust refusal.

In the first visits.len slots K radix-partitions one-based positions
by all 64 bits of the ID. The largest position goes at the end of each
equal range. Construction takes at most 64 partition passes and one
duplicate pass plus clearing any spare slots. The work counter follows
Rust callbacks, one per insert and one per active indexed query.
Actual lookup takes a binary search. The native comparison measures
indexing separately on strided visits with no spare capacity.

The vector catalogue is a projection over the caller's immutable schema.
Its input carries mode, flavor, nine version triples (presence, low, high),
then six counted row groups including observations. A second loan holds
counted UTF-8 bytes for names and features. K matches replacement names,
image roles and feature strings directly. Modes 3 through 5 implement
the runtime vector, filter and reader projections over six Cargo flags. The
result replaces the first five triples and supplies a counted sequence of
(row slot, field suffix) pairs for each group. Unmentioned fields and
groups still resolve against the input. The image feature override is
u32::MAX. An ordinary positive suffix appends the row's typography fields.
Retain the schema with this index, including any nested values.

## Retained navigation

The ordered triples in entry_index.lsrk hold references, outlet membership,
tops, effects, covered and modal roots, bound or selected entries, unbound
entries and modal groups. Use one word containing 1 for an empty index.
Word zero always names the next free word. Each six-word change contains
a presence flag and a five-word entry. Issue the removal before the
replacement. Use scene_index_prepare on a staging copy. It emits sorted
unique visit requests. Return one entry per request to scene_index_finish,
using a zero node for a deleted visit. Consume erase then insert for each
pair of nonzero ID edits. An odd value selects the modal set. Shift right
one bit to obtain the node. Publish the new index with the updated sets
only after both calls succeed. Discard the staging copy on short storage.

The host forwards only the requested rows. K maintains the relations,
derives ID edits and supplies reference ranges to referring and refs.
The sorted buffer needs linear moves on insertion and deletion. It
preserves the original entry read counts without reproducing the cost
of a tree insertion. The recorder compares every key, request, covered
and modal set and the references to outlet 7 after 44 changes in the
portable and native configurations.

## Independent checks

The recorder resolves Rust libraries from the current Cargo JSON messages.
Each of the 30 groups in oracle/vectors/ is compared byte for byte with a
fresh Rust recording. The K-only build uses the committed K declarations
and needs neither a Rust tree nor the oracle packets. The joined source
audit rejects duplicate names, unresolved calls and the known unsafe
forms. The portable build reserves a MiB for the stack.

The seeded native comparison covers at least a million samples per raw
and base64 EXGL, motion and shadow decoder. It includes truncation,
insertion, arbitrary tag bytes, control characters, UTF-8 damage and
padding changes. One million typed motion inputs also compare raw and
base64 encoding, including concurrent validation errors. Role tests
cover both catalogues. Whitespace, case mappings and Rust string Debug
escape classification are checked for every Unicode scalar. Grid comparisons
include 567 edge combinations and compare all result bits, including
NaNs and signed zeros. The codecs preserve transmitted bits. On the host
a Rust probe measures all four zero ties and compares the positive-zero
second operand used by shadow blur with K. Two opposite combinations
of overflow checks and debug assertions exercise counter rollover and
the state of the Cell after a caught panic. Growth tests use integer
capacities at the binding limit without allocating multi-gigabyte buffers.
Fields larger than one u32 loan still require chunking.

The skip runner mutates every exported scene binding one at a time.
Nineteen bindings have direct differential probes. The other 33 have
a clean control and targeted ABI checks including source bytes from
Rust, successful calls and refusals. Each skipped call must be reached
and fail a check. The Cargo overlay separately checks the reviewed
forwarding files against oracle/adapter/forwarders.json and records
successful foreign calls in the build scripts, test processes and a
supplementary Cargo example. That example calls the forwarded input
counter and image-style constructor, which the stock tests leave idle.
See [the audit response](AUDIT-RESPONSE.md) for limitations.

Before compilation the integration build checks the reviewed overlay.
For each of 43 foreign call sites it separately stages a stock method
or source family and a version retaining the call and substituting the
stock result. Both must fail at source admission. These are structural
controls. They stop before Rust type checking, so they cannot establish
that a substituted body would compile or execute. The successful-call
trace and the early-return tests provide separate runtime checks.

## Mutation evidence

The fixed controls in mutation-fixed.json bind each original K file,
clean joined tests, vectors embedded in the replay and changed program
to the scripts, compiler pin and every vendor file. The driver runs
changed controls in at most two workers. Use `--record` with
oracle/mutate.py in the prepared scene-check directory to retain new
failures after a review. The evidence separates execution and reuse.

The independent samples in mutation-inputs.json are checked by SHA-256.
For example, after preparing the Rust artifacts, repeat the grid sweep
from this directory with a writable temporary directory.

```bash
kmutate pixel_grid.lsrk --root . --max 40 --jobs 2 --seed 1 \
    --fast 'python3 oracle/fault.py pixel_grid' \
    --run 'bash oracle/grid-compare.sh' --out "$TMPDIR/grid.tsv"
```

The same pattern uses publication, walk, schema and visit comparison
scripts for publication, walk_stub, vector_build and authored_inert_work.
For these five modules the latest samples supersede earlier results.
Of 200 seeded changes, 184 were rejected and 16 have equivalence notes
in mutation-survivors.tsv. The tests for the five modules run first
against fixed vectors. Only survivors reach the native comparison or,
for the fixed covered-page fixture, Wasm replay.

The retained stack and payload samples in mutation-update7.tsv use
3214567e49a7c269f30b969994aa3e2fde1541a2. The 23 remaining historical
samples from mutation-audit.tsv use Update 5 at
91ed8193ec878057442a32463ff2c33e4a7b57be. They were kept at their
original pin. The manifest records current replay hashes for invalidation
alongside those historical results. It cannot retroactively attest the
old scripts. mutation-sample.tsv is retained for historical comparison.
