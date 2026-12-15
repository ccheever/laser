# Scene in Laser K

This is the interface plan for the pinned exact-scene package, including
the image catalogue. Check [coverage.csv](coverage.csv) for implemented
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

## Replay

From the lane root in Bash, with the supplied environment and pinned checkouts, run

```bash
source ./lane-env.sh
cd laser/examples/exact3/scene
bash oracle/check.sh
(cd ../../.. && npm run check)
```

The check joins K files in the order in oracle/check.sh under scratch,
tests the joined program, verifies both targets with Lean and runs the
Rust and Node drivers. oracle/main.rs links generated bindings to the
unmodified release rlib. oracle/mutate.py only edits scratch copies.

## Pixel slots

The grid consumes validated snapshot slots. Slot 0 is the virtual root,
and children and roots use last-child and previous-sibling links. The
first slot of the grid holds scale, 0, 0 and later slots hold presence,
x, y. K alone mutates that state. The caller supplies three f64 words
per slot, stack space for max(slot count, dirty count) u32 values and
one changed cell per non-root slot. A short loan returns u32::MAX
before writes. Keep slots stable until removal. A snapshot integration
must map arbitrary node IDs to these slots. The oracle uses identity slots.
