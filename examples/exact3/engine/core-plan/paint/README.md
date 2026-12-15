# Paint group

The interface below tracks the lead's frozen types and dispatch names. It
maps declarations to the K table layout and functions. See coverage.csv for evidence.
The session lends each writer its stores. The paint preparer allocates
immutable palettes, ramps, shadow layers, animation names and stops, resolves
winners by ordinal and owns dynamic keys and operations. A reader borrows
committed rows and projects the chosen operations to a fresh output.
It releases its snapshot before the session retires the backing stores.
The baked writer owns number and string maps, clear sets and dynamic binding
indices. It borrows style parsing, theme resolution, forest membership and
guarded forms through the plan links. Core owns the turn and written slots.
An ordinary failed prepare discards its candidate. A trap invalidates all
unpublished work. The reference implementation remains pinned and unchanged.

## Public interface and writer

### `src/baked.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `baked` | `baked.lsrk` | paint |
| `Prepare` | `cp_baked_request` and `cp_baked_prepare_with` | paint |
| `scalar_clear` | `cp_baked_scalar_clear` | paint |
| `mounts_any` | `cp_baked_mounts_any` | paint |
| `needs_table` | `cp_baked_needs_table` | paint |
| `prepare` | `cp_baked_prepare` | paint |
| `prepare_guarded` | `cp_baked_prepare_guarded` | paint |
| `prepare_with` | `cp_baked_prepare_with` | paint |

### `src/motion.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `press_opacity_active` | `cp_press_opacity_active` | paint |
| `press_scale_active` | `cp_press_scale_active` | paint |
| `AnimEasing (Linear, Ease, EaseIn, EaseOut, EaseInOut, CubicBezier)` | `CpAnimEasing` | paint |
| `AnimStop` | `CpAnimStop` | paint |
| `AnimStop::offset` | `CpAnimStop.offset_bits` | paint |
| `AnimStop::easing` | `CpAnimStop.easing` | paint |
| `AnimStop::opacity` | `CpAnimStop.opacity` | paint |
| `AnimStop::translate` | `CpAnimStop.translate` | paint |
| `AnimStop::scale` | `CpAnimStop.scale` | paint |
| `AnimStop::rotate` | `CpAnimStop.rotate` | paint |
| `AnimStop::background` | `CpAnimStop.background` | paint |
| `AnimEntry` | `CpAnimEntry` | paint |
| `AnimEntry::name` | `CpAnimEntry.name` | paint |
| `AnimEntry::duration_ms` | `CpAnimEntry.duration_bits` | paint |
| `AnimEntry::delay_ms` | `CpAnimEntry.delay_bits` | paint |
| `AnimEntry::iterations` | `CpAnimEntry.iterations` | paint |
| `AnimEntry::infinite` | `CpAnimEntry.infinite` | paint |
| `AnimEntry::paused` | `CpAnimEntry.paused` | paint |
| `AnimEntry::direction` | `CpAnimEntry.direction` | paint |
| `AnimEntry::fill_mode` | `CpAnimEntry.fill_mode` | paint |
| `AnimEntry::easing` | `CpAnimEntry.easing` | paint |
| `AnimEntry::stops` | `CpAnimEntry.stops` | paint |
| `AnimList` | `CpAnimList` | paint |
| `AnimList::new` | `cp_anim_list_new` | paint |
| `AnimList::entries` | `cp_anim_list_entries` | paint |
| `AnimList::is_exit` | `cp_anim_list_is_exit` | paint |

### `src/paint.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `paint` | `cp_paint module` | paint |
| `PaintValue (None, Current, Pair, Origin, Fit, Index, Opacity, Role, Points, Em, Percent)` | `CpPaintValue` | paint |
| `Tint (Current, Pair, Role)` | `CpColour` | paint |
| `VectorColor (None, Current, Pair, Role)` | `CpColour` | paint |
| `ScopeColor (Auto, Inherit, Pair)` | `CpColour` | paint |
| `Palette` | `CpSpan` | paint |
| `LinearFill` | `CpLinearFill` | paint |
| `LinearFill::axis` | `CpLinearFill.axis` | paint |
| `LinearFill::corner` | `CpLinearFill.corner` | paint |
| `LinearFill::ramps` | `CpLinearFill.ramps` | paint |
| `Gradient` | `retained CpLinearFill id` | paint |
| `PaintInputs` | `CpPaintInputs` | paint |
| `PaintInputs::shadows` | `CpPaintInputs op shadows` | paint |
| `PaintInputs::owned_shadows` | `CpPaintInputs.owned_shadows` | paint |
| `PaintInputs::background` | `CpPaintInputs op background` | paint |
| `PaintInputs::gradient` | `CpPaintInputs op gradient` | paint |
| `PaintInputs::roles` | `CpPaintInputs op roles` | paint |
| `PaintInputs::borders` | `CpPaintInputs op borders` | paint |
| `PaintInputs::object_fit` | `CpPaintInputs op object_fit` | paint |
| `PaintInputs::press_haptic` | `CpPaintInputs op press_haptic` | paint |
| `PaintInputs::foreground_blur` | `CpPaintInputs op foreground_blur` | paint |
| `PaintInputs::symbol_rendering` | `CpPaintInputs op symbol_rendering` | paint |
| `PaintInputs::symbol_palette` | `CpPaintInputs op symbol_palette` | paint |
| `PaintInputs::tint` | `CpPaintInputs op tint` | paint |
| `PaintInputs::corners` | `CpPaintInputs op corners` | paint |
| `PaintInputs::placeholder` | `CpPaintInputs op placeholder` | paint |
| `PaintInputs::z_index` | `CpPaintInputs op z_index` | paint |
| `PaintInputs::opacity` | `CpPaintInputs op opacity` | paint |
| `PaintInputs::fill` | `CpPaintInputs op fill` | paint |
| `PaintInputs::stroke` | `CpPaintInputs op stroke` | paint |
| `PaintInputs::translate` | `CpPaintInputs op translate` | paint |
| `PaintInputs::translate_percent` | `CpPaintInputs op translate_percent` | paint |
| `PaintInputs::translate_z` | `CpPaintInputs op translate_z` | paint |
| `PaintInputs::scale` | `CpPaintInputs op scale` | paint |
| `PaintInputs::skip_transition` | `CpPaintInputs op skip_transition` | paint |
| `PaintInputs::scale_origin` | `CpPaintInputs op scale_origin` | paint |
| `PaintInputs::color_scheme` | `CpPaintInputs op color_scheme` | paint |
| `PaintInputs::accent_color` | `CpPaintInputs op accent_color` | paint |
| `PaintInputs::caret_color` | `CpPaintInputs op caret_color` | paint |
| `PaintInputs::glass_tint` | `CpPaintInputs op glass_tint` | paint |
| `PaintInputs::press_opacity` | `CpPaintInputs op press_opacity` | paint |
| `PaintInputs::press_opacity_to` | `CpPaintInputs op press_opacity_to` | paint |
| `PaintInputs::press_scale` | `CpPaintInputs op press_scale` | paint |
| `PaintInputs::press_background_color` | `CpPaintInputs op press_background_color` | paint |
| `PaintInputs::enter_anims` | `CpPaintInputs op enter_anims` | paint |
| `PaintInputs::owned_enter_anims` | `CpPaintInputs.owned_enter_anims` | paint |
| `PaintInputs::exit_anims` | `CpPaintInputs op exit_anims` | paint |
| `PaintInputs::owned_exit_anims` | `CpPaintInputs.owned_exit_anims` | paint |
| `PaintInputs::scroll_edge_effect` | `CpPaintInputs op scroll_edge_effect` | paint |
| `PaintInputs::scroll_edge_hidden` | `CpPaintInputs op scroll_edge_hidden` | paint |
| `PaintInputs::symbol` | `cp_paint_inputs_symbol` | paint |
| `PaintOp` | `CpPaintOp` | paint |
| `PaintOp::field` | `CpPaintOp.field` | paint |
| `PaintOp::value` | `CpPaintOp.value` | paint |
| `PaintOp::z_index` | `cp_paint_op` code 0 | paint |
| `PaintOp::opacity` | `cp_paint_op` code 1 | paint |
| `PaintOp::background` | `cp_paint_op` code 2 | paint |
| `PaintOp::border` | `cp_paint_op` code 3 and `cp_paint_indexed` | paint |
| `PaintOp::border_current` | `cp_paint_op` code 4 and `cp_paint_indexed` | paint |
| `PaintOp::fill` | `cp_paint_op` code 5 | paint |
| `PaintOp::stroke` | `cp_paint_op` code 6 | paint |
| `PaintOp::role` | `cp_paint_op` code 7 and `cp_paint_indexed` | paint |
| `PaintOp::tint` | `cp_paint_op` code 8 | paint |
| `PaintOp::symbol_rendering` | `cp_paint_op` code 9 | paint |
| `PaintOp::fit` | `cp_paint_op` code 10 | paint |
| `PaintOp::points` | `cp_paint_op` code 11 and `cp_paint_indexed` | paint |
| `PaintOp::em` | `cp_paint_op` code 12 and `cp_paint_indexed` | paint |
| `PaintOp::percent` | `cp_paint_op` code 13 and `cp_paint_indexed` | paint |
| `PaintOp::translate` | `cp_paint_op` code 14 | paint |
| `PaintOp::translate_percent` | `cp_paint_op` code 15 | paint |
| `PaintOp::translate_z` | `cp_paint_op` code 16 | paint |
| `PaintOp::transform_origin` | `cp_paint_op` code 17 | paint |
| `PaintOp::skip_transition` | `cp_paint_op` code 18 | paint |
| `PaintOp::foreground_blur` | `cp_paint_op` code 19 | paint |
| `PaintOp::press_haptic` | `cp_paint_op` code 20 | paint |
| `PaintOp::scale` | `cp_paint_op` code 21 | paint |
| `PaintOp::color_scheme` | `cp_paint_op` code 22 | paint |
| `PaintOp::accent_color` | `cp_paint_op` code 23 | paint |
| `PaintOp::caret_color` | `cp_paint_op` code 24 | paint |
| `PaintOp::glass_tint` | `cp_paint_op` code 25 | paint |
| `PaintOp::scroll_edge_effect` | `cp_paint_op` code 26 | paint |
| `PaintOp::scroll_edge_hidden` | `cp_paint_op` code 27 | paint |
| `PaintOp::press_opacity` | `cp_paint_op` code 28 | paint |
| `PaintOp::press_opacity_to` | `cp_paint_op` code 29 | paint |
| `PaintOp::press_scale` | `cp_paint_op` code 30 | paint |
| `PaintOp::press_background_color` | `cp_paint_op` code 31 | paint |
| `PaintRows` | `CpPaintRows` | paint |
| `MetricLink` | `cp_paint_link_step` request 3 | paint |
| `PaintUnit` | `CpPaintUnit` | paint |
| `PaintUnit::prepare` | `cp_paint_link_step` and `cp_paint_prepare` | paint |
| `FIXED` | `CP_FIXED` | paint |
| `BOUND` | `CP_BOUND` | paint |
| `fixed_with` | `cp_paint_fixed_with` | paint |
| `bound_with` | `cp_paint_bound_with` | paint |
| `dynamic_bound_with` | `cp_paint_dynamic_bound_with` | paint |
| `Reader` | `CpReader` | paint |
| `Reader::list_generation` | `cp_reader_list_generation` | paint |
| `Reader::list_total_count` | `cp_reader_list_total_count` | paint |
| `Reader::paint` | `cp_reader_paint` | paint |

### `src/paint_field.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `PaintField (Background, ObjectFit, SymbolRendering, SymbolPalette, Tint, Shadows, Gradient, ZIndex, Opacity, PressHaptic, ForegroundBlur, Fill, Stroke, Translate, TranslatePercent, TranslateZ, Scale, Transition, TransformOrigin, ColorScheme, AccentColor, CaretColor, GlassTint, ScrollEdgeEffect, PressOpacity, PressOpacityTo, PressScale, PressBackgroundColor, Animation, ExitAnimation, ScrollEdgeHidden, Border, Corner)` | `CpPaintField` | paint |
| `PaintField::supports_open_scalar` | `cp_paint_field_supports_open_scalar` | paint |
| `field` | `cp_field` | paint |

### `src/shadows.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `ShadowColour (Fixed, Pair)` | `CpColour` | paint |
| `ShadowLayer` | `CpShadowLayer` | paint |
| `ShadowLayer::geometry` | `CpShadowLayer.geometry` | paint |
| `ShadowLayer::colour` | `CpShadowLayer.colour` | paint |
| `ShadowLayer::inset` | `CpShadowLayer.inset` | paint |
| `ShadowList` | `CpShadowList` | paint |
| `ShadowList::new` | `cp_shadow_list_new` | paint |
| `ShadowList::layers` | `cp_shadow_list_layers` | paint |

The paint module reexports the field, shadow and motion items above.
Reader dereference projects CpReader.core. Crate-private Mounted and
Operands live in the baked writer. BoundStyle and Baked dispatch via
explicit rows. Equality of retained values compares contents.

Run ./check.sh with RUST_TREE pointing at the pin, LASER and LASER_LEAN_CHECK
pointing at the compiler and verifier, and CARGO_TARGET_DIR and LASER_CACHE_DIR
in scratch. The benchmark compares paired release samples of field
lookup on the same variable-length names. Count wall time per batch with a
checked checksum and record memory separately. No shipping decision follows.

## Implemented boundaries

Read the public table as an inventory of logical operations. The
PaintOp constructors share `cp_paint_op(code, a, b, sub, edit op)`. Codes 0 through 31 are
in table order, from z_index through press_background_color. Sub is the
side, presence, percentage mask, variant or packed role field. The output
holds packed field, PaintValue tag, x, y, mask and constructor. Index y
is the presence bit. Field occupies the low byte, side the high bytes.
`cp_field` returns all ones for no match. The open predicate takes only
the tag. `cp_paint_indexed` retains both halves of a full host index,
including out-of-range values. Row conversion refuses indices above
three. `cp_paint_op_equal` compares the public fields including the
full index and skips the selected callback. `cp_paint_apply` receives a constructed op and three binary32
words (width, height, effective font size). `cp_paint_inputs_symbol`
returns rendering below count in one u64. `cp_reader_paint` produces
six list ids and 46 three-word slots (presence or colour variant plus
one, x, y). Scalar slots 0 through 30 use PaintField order. The remaining
slots are four borders, four corners, five roles, layout transition and
placeholder. Absent lists use 0xffffffff. Shadow storage is independent
of a borrowed layer. Enter and exit each clear the other ownership mode
of the same list. See oracle/ops.lsrk and oracle/rows.lsrk for calls.

### Storage

The K routines allocate within mutable slices on loan from CpSession.
They validate the input, check capacity and advance their own high water
marks. The caller owns backing capacity, supplies a fresh candidate
for preparation and retains the published generation until retirement.
Status 0 succeeds, 1 rejects a malformed input, 2 needs more storage, 3
requests parser data, 4 means no matching declaration. Failed candidates
are discarded. Work on an unexpected trap is unknown.

Paint values live in one immutable byte store per plan generation.
`cp_paint_lifetime` actions 0 through 3 begin, acquire, release and retire.
Use a fresh nonzero generation on reuse. `cp_paint_retain` deduplicates
canonical payloads. `cp_paint_resolve` returns byte spans to live readers.
All lengths and numeric payloads use little-endian u32 unless specified.

* Palette payloads contain zero or more triples of unrestricted u32 words. A gradient
  begins with two axis words, a corner byte and two counts, then pairs for
  both ramps. A missing gradient is represented by the optional id.
* A shadow list starts with its length. Each layer has four geometry
  words, a tag byte (fixed or pair), one or two colours and an inset byte.
* An animation list starts with an exit byte and count. Entries hold
  counted UTF-8 bytes, duration, delay, iterations, infinite, paused,
  direction and fill bytes, easing and counted stops. Easing is a tag
  byte with four words for cubic only. Stops have an offset and a mask
  byte for the six optional fields, then present data in Rust order.
  List accessors validate the span and return the count. The span itself
  contains the borrowed entries. Invalid lists return 0xffffffff.

Text, retained payloads, the regional registry and dynamic operations
each have a separate u32 directory. Use zeroed space for 2 + 4*N words
for N entries, growing geometrically while preserving prior contents.
K relinks the chains after growth. Keep directories with their stores
until retirement. Hash matches always require exact key equality.
The baked table keeps its whole capacity. Each input can produce three
records. The adapter reserves six slots of six words per input after
the two-word header. Mount lookups take sorted binding ids.
Paint preparation needs four words plus six per candidate. K sorts by
node, ordinal and input order, retains the final winner for each key,
then discards fixed clears. This preserves overwrite order without a
second copy of the sorted rows.

### Binding and reading

Pass raw number bits as low/high words. The string interner returns a
canonical offset for validated UTF-8. A seven-word declaration starts
with its CpDeclaration tag. Payloads are a six-word PaintOp, a retained
id and optional exit flag, a placeholder pair, or a clear flag. Input
contracts and table layouts are next to the corresponding functions.

`cp_paint_bind` groups equivalent declarations in first-seen order.
`cp_paint_choice_index` preserves signed zero and explicit spellings
over resolved aliases. Dynamic keys include ordinal and written bit.
A missing parsed value on a new nonempty dynamic key returns 3.
A hit or an empty value needs no parse. The publish calls return core
write descriptors. Only the session applies them. If word five requests
a warning, cp_paint_translate_warning formats it using the original view
id. A short buffer receives no partial write. `cp_paint_prepare`
reads linked binding facts, chooses last winners, removes fixed clears
and builds a mask and ordered source table. `cp_paint_rows` yields a
one-based row start and count. The reader matches mask collisions by
declaration. It borrows the committed property table and updates the
comparison counter. The window methods consume slot-keyed completion
rows from the window owner.

`cp_baked_prepare_with` and its two specialisations consume linked
declaration facts. `cp_baked_get` handles typed, clear and fallback
lookups. Bit 32 requests the binding indexed by the low word. Use
`cp_baked_finish` on its parsed declaration. `cp_baked_mount_operands`
selects the present stores. Values use handles in the style writer.

### Adapter and product links

The Rust overlay iterates the borrowed Plan records and exchanges
integer requests and completions. `cp_paint_link_step` chooses between
literal, theme, metric, declaration, guarded and dynamic links.
`cp_baked_request` sequences the style property, raw literal, declared
value, theme and guarded-form lookups. The providers are in other
source files. Their pinned Rust implementations supply these values
in the overlay. `cp_baked_mount_request` orders the operand requests.
`cp_baked_resolve` selects a fallback binding. `cp_paint_dispatch`
and `cp_paint_inline_binding` select the publication path, then K
selects a write and the adapter invokes the corresponding Turn method.
`cp_paint_property_request` names the property and width for a reader.
The core and window owners supply text, property and window values.

The adapter holds typed views to satisfy the original Rust borrowing
API. It supplies backing vectors and opaque values, and translates
field and enum representations at the boundary. Lookup, interning,
row placement, winner selection, list selection, reader projection
and retirement use the K tables. Only the scratch crate is rewritten.
The shipping implementations and all test files stay unchanged.

### Checking

The fixed order in join.txt follows the frozen schema and whole text
helpers from base snapshot 006. Native schema testing also uses a
sibling import. With the shared environment alone, the check uses
EXACT3_BASE and a fresh temporary target. Set RUST_TREE to choose a
disposable reference, EXACT3_PIN for a tree without Git, and K_PIN or
LASER_PIN for the compiler revision. All paths come from the checkout
or environment. The check disables release LTO so that direct rustc
links work with the system linker. On macOS it respects SDKROOT and
otherwise uses xcrun, preferring an installed 26.x SDK.

* `./check.sh replay` uses committed vectors and needs no Rust source.
* `./check.sh differential` runs Lean, Rust comparison, generation,
  native three-build replay, Wasm, scaling and the named mutations.
  Stored words and signed zeros compare exactly. Arithmetic NaNs
  compare by class. The bytecode and forest check is included when the
  sibling groups are present and can run alone with `./check.sh linked`.
* `./check.sh probe` runs through the Wasm comparison. It requires the
  same observations from the stock crate and the real overlay, including
  the private calls in oracle/private.rs. The export list comes from the
  generated Rust bindings. Every entry must run on the normal path.
  The probe tracks the source location of each call. Every export and
  each individual caller of a shared export is skipped in a separate
  run. Each skip must change the output or abort that adapter process.
  Evidence records caller names, locations, counts and skip outcomes.
* `./oracle/faults.sh rows baked shadows motion paint_field paint`
  samples ten mutations per file by default. Each run joins the changed
  copy with its dependencies and compares it with the relevant committed
  vectors. MUTATIONS sets the sample size. Reports are in oracle/mutations.
  This command returns 1 for any survivor, including the two equivalent
  motion guards explained in mutation-survivors.tsv.
* `./check.sh bench` records paired field lookup timings and peak RSS.
* `./check.sh integrate` runs the two stock and two adapted Cargo suites.
  The host admission generator and library link the K archive. Stock
  and adapted build products have separate fresh target directories.
  Only the runtime test bindings log successful K calls. Both packages
  must produce such a log. The check compares names, verdicts and the
  emitted census hash and returns an error on any failing suite.
  This phase writes integration.json. The default `./check.sh` includes
  both phases and writes evidence.json.

The six production files contain 1,573 lines of K. The adapter and
installer account for 1,818 lines. The other oracle sources and check.sh
account for 3,089 lines. These counts exclude vectors, generated bindings,
vendored code, evidence and mutation reports. Only the five Rust paths
in coverage.csv contribute to the coverage total.
