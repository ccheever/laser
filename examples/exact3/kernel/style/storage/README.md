# Style storage

This is the storage group in [PLAN](../PLAN.md). The lead has already
published the parser, generator, diagnostic and patch modules at crate
root. Each definition enters the join once. The [storage ledger](coverage.csv)
owns all twelve rows. The [crate ledger](../coverage.csv) aggregates
group results. The group runner scans the tables for duplicate
rows and counts newlines from pinned Rust. See [the audit response](AUDIT-RESPONSE.md)
for how the generated code and the adapters divide the work.

## Public interface and ownership

The table includes declarations emitted by the build. Entries describe
the agreed interface. See the ledger for the subset implemented. Enum
payloads in KsError follow the [domain mapping](../LEAD-NOTES.md#shared-errors).
The caller owns immutable UTF-8 input and lends exclusive output space.
K validates, selects and fills the published prefix. Failed requests
publish no result. Callers drop staging buffers on traps.

| Source | Rust public items | K interface | State owner |
|---|---|---|---|
| ratio | `AspectRatio` (`auto`, `ratio`) | `KsAspectRatio` | value caller |
| ratio | `AspectRatio::parse`, `AspectRatio::css`, `AspectRatio::preferred`, `AspectRatio::defers_to_natural`, `AspectRatio::content_box` | `ks_aspect_ratio_parse`, `ks_aspect_ratio_css`, `ks_aspect_ratio_preferred`, `ks_aspect_ratio_defers_to_natural`, `ks_aspect_ratio_content_box` | value caller |
| position_try | `PositionTryFallbacks` | `KsPositionTryFallbacks` | value caller |
| position_try | `PositionTryFallbacks::fmt` (Debug) | `ks_position_try_fallbacks_debug` | value caller |
| position_try | `BlockTactic` | `KsBlockTactic` | value caller |
| position_try | `PositionTryFallbacks::parse`, `PositionTryFallbacks::css` | `ks_position_try_fallbacks_parse`, `ks_position_try_fallbacks_css` | value caller |
| position_try | `BlockTactic::from_sides`, `BlockTactic::sides` | `ks_block_tactic_from_sides`, `ks_block_tactic_sides` | value caller |
| style/viewport | `ViewportUnit` (`Vw`, `Vh`, `Vmin`, `Vmax`, `Svw`, `Svh`, `Lvw`, `Lvh`, `Dvw`, `Dvh`) | `u32 tag` | value caller |
| style/viewport | `ViewportUnit::ALL`, `ViewportUnit::name`, `ViewportUnit::basis` | `ks_viewport_unit_all`, `ks_viewport_unit_name`, `ks_viewport_unit_basis` | value caller |
| generated | `exact_schema::*` | vendor/kernel/schema exports | provider |
| generated | `storage::*` | alias of defining row | provider |
| generated | `InheritedStyle` | `KsInheritedStyle` | schema and snapshot |
| generated | `OrdinaryRows` (`width`, `height`, `min_width`, `min_height`, `max_width`, `max_height`, `padding_top`, `padding_right`, `padding_bottom`, `padding_left`, `margin_top`, `margin_right`, `margin_bottom`, `margin_left`, `flex_direction`, `flex_wrap`, `justify_content`, `align_items`, `align_self`, `align_content`, `flex_grow`, `flex_shrink`, `flex_basis`, `position_type`, `top`, `right`, `bottom`, `left`, `row_gap`, `column_gap`, `display`, `box_sizing`, `overflow_x`, `overflow_y`, `grid_auto_flow`, `justify_items`, `direction`, `border_width_top`, `border_width_right`, `border_width_bottom`, `border_width_left`, `background_color`, `opacity`, `border_radius_top_left`, `border_radius_top_right`, `border_radius_bottom_right`, `border_radius_bottom_left`, `caret_color`, `font_size`, `font_weight`, `font_style`, `font_family`, `text_align`, `line_height`, `letter_spacing`, `text_decoration_line`, `font_variant_numeric`, `line_clamp`, `text_color`, `white_space`, `field_sizing`, `overflow_wrap`, `border_style_top`, `border_style_right`, `border_style_bottom`, `border_style_left`, `wrap_flow`, `shape_margin`, `interpolate_size`, `fill`, `stroke`, `stroke_width`, `stroke_linecap`, `stroke_linejoin`, `stroke_miterlimit`, `stroke_dasharray`, `stroke_dashoffset`, `fill_opacity`, `stroke_opacity`, `fill_rule`, `visibility`, `paint_order`, `clip_rule`, `text_anchor`, `dominant_baseline`, `pointer_events`, `marker_start`, `marker_mid`, `marker_end`, `color_interpolation_filters`, `text_transform`, `accent_color`, `appearance`, `text_shadow`, `text_stroke_width`, `text_stroke_color`, `symbol_rendering`, `symbol_palette`, `cursor`, `order`, `text_indent`, `hyphens`, `column_count`, `column_fill`, `widows`, `orphans`, `break_before`, `break_after`, `break_inside`, `dynamic_range_limit`, `color_scheme`, `control_size`, `text_box_trim`, `text_box_edge`, `outline_style`, `text_wrap_style`, `mode`, `font_stretch`, `font_variation_settings`, `font_optical_sizing`, `font_smoothing`, `font_variant_ligatures`, `font_feature_settings`, `local_inset_top`, `local_inset_right`, `local_inset_bottom`, `local_inset_left`, `image_rendering`, `rare`, `cold`) | `KsRows` | schema and snapshot |
| generated | `RareRows` (`aspect_ratio`, `grid_template_columns`, `grid_template_rows`, `grid_column`, `grid_row`, `clip_path`, `shape_outside`, `stop_color`, `stop_opacity`, `svg_mask`, `flood_color`, `flood_opacity`, `lighting_color`, `exit_animation`, `layout_transition`, `drag_timeline`, `animation_timeline`, `timeline_scope`, `mask_image`, `corner_shape`, `perspective_origin`, `column_width`, `animation_trigger`, `scroll_padding_top`, `scroll_padding_right`, `scroll_padding_bottom`, `scroll_padding_left`, `fit`, `placeholder_color`, `scroll_margin_top`, `scroll_margin_right`, `scroll_margin_bottom`, `scroll_margin_left`, `zoom`, `vertical_align`, `baseline_shift`, `border_spacing`, `outline_width`, `outline_color`, `outline_offset`, `tint_adjustment`, `hit_slop_top`, `hit_slop_right`, `hit_slop_bottom`, `hit_slop_left`, `glass_tint`, `scroll_timeline_name`, `scroll_timeline_axis`, `view_timeline_name`, `view_timeline_axis`, `view_timeline_inset`, `safe_area`, `inset_block_start`, `inset_block_end`, `inset_inline_start`, `inset_inline_end`, `content_visibility`, `contain_intrinsic_height`) | `KsRows` | schema and snapshot |
| generated | `Rare` | `KsRows` | schema and snapshot |
| generated | `ColdRows` (`z_index`, `border_color_top`, `border_color_right`, `border_color_bottom`, `border_color_left`, `box_shadow`, `backdrop_filter`, `translate`, `scale`, `rotate`, `object_fit`, `text_overflow`, `transition`, `overscroll_behavior_x`, `overscroll_behavior_y`, `scroll_snap_type`, `scroll_snap_align`, `touch_action`, `scrollbar_width`, `tint_color`, `scroll_behavior`, `cx`, `cy`, `r`, `x`, `y`, `rx`, `ry`, `transform`, `transform_origin`, `transform_box`, `vector_effect`, `mask_type`, `filter`, `mix_blend_mode`, `isolation`, `background_image`, `press_scale`, `animation_range`, `background_clip`, `rotate_axis`, `translate_z`, `perspective`, `backface_visibility`, `symbol_value`, `symbol_effect`, `press_haptic`, `content_transition`, `scroll_edge_effect`, `hover_effect`, `smart_invert`, `background_attachment`, `resize`, `user_select`, `position_area`, `translate_percent`, `column_rule_width`, `column_rule_style`, `column_rule_color`, `control_corner_style`, `position_try_fallbacks`, `press_opacity`, `press_background_color`, `press_color`, `press_opacity_to`, `translate_velocity`, `scroll_snap_stop`, `press_cursor`, `scroll_edge_effect_hidden`) | `KsRows` | schema and snapshot |
| generated | `Cold` | `KsRows` | schema and snapshot |
| generated | `AnimationDeclaration` | `KsRows` | schema and snapshot |
| generated | `Ordinary` | `KsRows` | schema and snapshot |
| generated | `StyleProps` (`mask`, `written`, `relative`, `ordinary`, `animation`) | `KsStyleProps` | schema and snapshot |
| generated | `StyleProps::set_resolved` | `ks_style_props_pixels`, `ks_style_props_set_resolved`, `ks_storage_resolve`, `ks_storage_set_fields` | The typed owner supplies the converted patch and applies the returned selection |
| generated | `InheritedStyle::new`, `InheritedStyle::copy_rows`, `InheritedStyle::changed_mask` | `ks_inherited_style_new`, `ks_inherited_style_copy_rows`, `ks_inherited_style_changed_mask`, `ks_storage_typed` | schema and snapshot |
| generated | `Rare::is_initial`, `Rare::rows`, `Rare::share` | `ks_rare_is_initial`, `ks_rare_rows`, `ks_rare_share` | schema and snapshot |
| generated | `Cold::is_initial`, `Cold::rows`, `Cold::share` | `ks_cold_is_initial`, `ks_cold_rows`, `ks_cold_share` | schema and snapshot |
| generated | `AnimationDeclaration::rows`, `AnimationDeclaration::share` | `ks_animation_declaration_rows`, `ks_animation_declaration_share` | schema and snapshot |
| generated | `Ordinary::rows`, `Ordinary::share` | `ks_ordinary_rows`, `ks_ordinary_share` | schema and snapshot |
| generated | `StyleProps::with_rows`, `StyleProps::apply_patch`, `StyleProps::clear`, `StyleProps::copy_rows`, `StyleProps::changed_mask` | `ks_style_props_with_rows`, `ks_style_props_apply_patch`, `ks_style_props_clear`, `ks_style_props_copy_rows`, `ks_style_props_changed_mask` | schema and snapshot |
| generated | `StyleProps::cleared_mask`, `StyleProps::decode_patch`, `StyleProps::encode_overlaid`, `StyleProps::check_finite`, `StyleProps::check_finite_rows` | `ks_style_props_cleared_mask`, `ks_style_props_decode_patch`, `ks_style_props_encode_overlaid`, `ks_style_props_check_finite`, `ks_style_props_check_finite_rows` | schema and snapshot |
| generated | `StyleProps::validate_domain`, `StyleProps::set_dynamic`, `StyleProps::get`, `StyleProps::clear_authored`, `StyleProps::encode_patch` | `ks_style_props_validate_domain`, `ks_style_props_set_dynamic`, `ks_style_props_get`, `ks_style_props_clear_authored`, `ks_style_props_encode_patch` | schema and snapshot |
| error | `ViewId` | `u32` | schema and snapshot |
| error | `StyleDomainError` (`InvalidLineHeight`, `NonFinite`, `AutoNotAdmitted`, `PercentNotAdmitted`, `TooManyTracks`, `InvalidGridTrack`, `InvalidGridSpan`, `InvalidTransition`, `InvalidAnimation`) | `KsError` | schema and snapshot |
| error | `DecodeError` (`InvalidRelativeLength`, `InvalidLineHeight`, `Truncated`, `BadColorValue`, `BadAutoI32`, `BadMagic`, `BadClipPath`, `BadShapeOutside`, `BadAspectRatio`, `BadBackgroundImage`, `BadBoxShadow`, `BadBackdropFilter`, `BadRotateAxis`, `BadSymbolPalette`, `BadTextShadow`, `BadFontVariations`, `BadFontFeatures`, `BadMaskImage`, `BadCornerShape`, `BadDragTimeline`, `BadAnimationTimeline`, `BadAnimationRange`, `BadTimelineScope`, `BadTimelineName`, `BadViewTimelineInset`, `BadPositionTryFallbacks`, `BadPaint`, `BadDashArray`, `BadTransform`, `BadTransformOrigin`, `BadPaintOrder`, `BadMarker`, `BadFilter`, `BadAnimation`, `InvalidAnimation`, `UnsupportedRevision`, `SchemaDigestMismatch`, `BadHeaderLength`, `FrameLengthMismatch`, `FrameNotAligned`, `ReservedFlags`, `NonZeroPadding`, `UnknownOpcode`, `UnknownNodeType`, `UnknownProp`, `UnknownPropKind`, `PropKindMismatch`, `UnknownEnumValue`, `AutoNotAdmitted`, `PercentNotAdmitted`, `UnknownDimensionKind`, `InvalidComparison`, `UnknownTrackKind`, `TooManyTracks`, `InvalidGridTrack`, `UnknownPlacementKind`, `InvalidGridSpan`, `TooManyTransitions`, `UnknownTransitionProperty`, `UnknownEasing`, `UnknownStepPosition`, `TooManyEasingStops`, `InvalidTransition`, `ReservedMaskBits`, `TooManyChildren`, `TooManyLooks`, `LookState`, `InvalidUtf8`, `StringTooLong`, `TrailingPayload`, `PayloadOverrun`, `NonFinite`, `SectionOverrun`, `ChecksumMismatch`, `MissingSection`, `UnexpectedSectionCount`, `UnexpectedSection`, `InvalidSectionLayout`, `TrailingSection`, `UnknownRowFlags`, `DuplicateNode`, `NonFiniteFrame`, `InvalidTopology`, `NonCanonicalBool`, `DuplicateProp`, `NonFiniteProp`) | `KsError` | schema and snapshot |
| error | `StyleValueError` (`WrongKind`, `UnknownEnumValue`, `AutoNotAdmitted`, `OutOfRange`, `BadColor`, `Unsupported`, `BadGridTracks`, `BadGridPlacement`, `BadEnv`, `BadComparison`, `BadTransition`, `BadShapeOutside`, `BadClipPath`, `BadAspectRatio`, `BadBackgroundImage`, `BadTextShadow`, `BadFontVariations`, `BadFontFeatures`, `BadMaskImage`, `BadCornerShape`, `BadDragTimeline`, `BadAnimationTimeline`, `BadAnimationRange`, `BadTimelineScope`, `BadTimelineName`, `BadViewTimelineInset`, `BadPositionTryFallbacks`, `BadRotateAxis`, `BadSymbolPalette`, `BadTextStroke`, `BadBoxShadow`, `BadBackdropFilter`, `BadPaint`, `BadDashArray`, `BadTransform`, `BadTransformOrigin`, `BadPaintOrder`, `BadMarker`, `BadFilter`, `BadAnimation`) | `KsError` | schema and snapshot |
| lib | `exact_schema::{apple_symbol_name, bars, confirmation, detents, safe_area, symbol_path, symbol_path_in, ControlKind, Icon, SymbolPath, SymbolSet}` | vendor/kernel/schema exports | provider |
| lib | `exact_schema::bars::{authored_row_box, authored_subtitle_box}` | `sc_row_box` with column and subtitle flags | provider |
| lib | `exact_schema::bars::TIME_FORMATS as FORMATS` | `sc_time_format` | provider |
| lib | `control::{Choice, Progress, Range}` | alias of defining row | provider |
| lib | `error::{DecodeError, StyleDomainError, StyleValueError}` | alias of defining row | provider |
| lib | `generated::*` | alias of defining row | provider |
| lib | `props::{PropList, PropValue}` | alias of defining row | provider |
| lib | `shape::ShapeOutside` | alias of defining row | provider |
| lib | `style::{link_segments, uses_env, BoxShadow, Color, ColorValue, Dimension, Edge, Env, EnvRefusal, GridFitContent, GridLine, GridPlacement, GridRepeat, GridRepeatCount, GridTrack, GridTrackComponent, GridTrackMax, GridTrackMin, GridTracks, LineHeight, Rect, Region, RowValue, SegmentVar, StyleValue, TitleBarVar, Transitions, Vec2, ViewportUnit}` | alias of defining row | provider |
| lib | `grouped`, `time`, `clip`, `control`, `corner`, `decorations`, `error`, `generated`, `gradient`, `mono_text`, `position_try`, `props`, `ratio`, `row_json`, `shape`, `style`, `style_tree`, `svg`, `timeline`, `wire` | module prefixes as below | defining group |
| lib | `diagnostic` | `ks_storage_render`, `ks_storage_stderr`, `ks_lib_diagnostic` | Rust retains the OS handle and opaque formatter callbacks |
| error | Domain conversion, Debug, Display, equality and Error markers | `ks_decode_error_from_style_domain_error`, `ks_error_debug`, `ks_error_format`, `ks_error_equal`, ABI markers | K owns discriminants and formatting decisions. Rust lends static text and formats primitive fields. |
| build | `main`, `generate` | `ks_storage_file`, `ks_build_file_requests`, `ks_build_schema`, `ks_generate` | K owns the request sequence, schema decode, staging and generation. Host performs IO. |
| build/codec | `role_default` | `ks_role_default` role branch | K searches borrowed eight-column colors. |
| build/rare, cold, validate | private emitters | `ks_emit_storage`, `ks_write_validate_domain` | K writes the schema and refusal text. |
| ratio, position_try | Default | `ks_aspect_ratio_default`, `ks_position_try_fallbacks_default`, `ks_block_tactic_default` | K returns by value. |

The full type and field inventory appears in [the crate map](../README.md).
Inherited snapshots keep only the inherited columns in schema order,
independent of explicit and written masks. K owns the projection, copy
selection and changed mask. A typed payload owner retains selected values
until the snapshot is destroyed. K compares 43 inline values and 20 field streams.
The overlay borrows those fields from the two live snapshots. The shared block primitives manage K slot holds.
Rust still provides Arc and references for public Rust field access.
The six regression tests remain Rust.

Run `./check.sh` with the Laser and Rust environments from
[PORTING](../../../PORTING.md). Use `./check.sh bench` for the
seven-input ordered fallback workload. Compare answers and checksums
first. Record nine paired samples of optimized Rust, K through the
adapter and a Rust control after warmup. Report median relative latency
and process peak RSS without a shipping decision.

## What the group adds

| Module | Operations in K | Boundary |
|---|---|---|
| basis | Choose a signed-zero tie policy for min and max of the selected viewport or screen | The host supplies the target policy |
| inherit | Construct the list of 63 inherited IDs, filter copies and map changed fields to the schema mask | The owner lends typed fields |
| snapshot | `ks_storage_capture` and `ks_storage_project` fill four KsRows blocks and a KsPropertySnapshot. `ks_storage_inherit` and `ks_storage_delta` copy selected fields and compare the retained values | Rust lends immutable field and composite owners and provides the two independent masks. K writes the row arrays and returns the handles. |
| typed | Check compact view alignment, compare inherited fields and resume the setter with the shared typed result | Owners retain strings, lists, interned comparisons and colors until the call returns |
| diagnostic | Render three typed formats and borrowed UTF-8, direct retries and release the lock | Opaque Rust formatters use the streaming callback protocol |
| file | Request the next build operation and return its path atomically | The host supplies path space and executes the requested I/O |
| relative | `ks_storage_relative` validates and merges two sorted sequences, removes selected absences and preserves raw bits | The host provides comparison loans and installs the returned prefix |
| resolved | Compare converted numbers, point dimensions and explicit line heights. Resume the shared setter with typed equality to choose a single row or leave the output alone | The owner lends two KsRowValue records, lends converted fields on request and keeps the relative and written state |
| domain | Check the continuation, request the next applicable rule and select the first error | Finite scan and the individual child predicates are separate calls |
| patch | Select ordered writes and the per-row source, schedule grid decoding exactly once | Reader, writer and grid owners operate on typed payloads |
| fields | Classify all 256 IDs, widen scalar words, select absent keywords, request one conversion group and stage the mask | Child owners convert values and update relative data before the host installs the new mask |

The group uses the crate's frozen types, numeric and schema providers
and the existing base snapshot. The companion schema provider selects
previously unlinked reexports from that same vendor tree. No private
copies are needed. The column tables describe the pinned schema.
Regenerate the Rust oracle and recheck all IDs when that schema changes.

Three ownership gaps remain. The shared parser collapses different
deserialization errors to one failure code. The adapter still owns
concrete Rust storage, its destructors, closures and typed child values.
The public Rust module and formatter retain their typed export and
borrowed-argument responsibilities. See [integration notes](NOTES.md).

## Reproduction

Run from the group directory with LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR and K_PIN set. The normal check and
benchmark also use RUST_TREE, EXACT3_PIN and RUSTUP_TOOLCHAIN. Use
absolute paths for environment directories and separate build roots
for simultaneous invocations. The check reads the compiler commit
from `$LASER --version` and verifies it against K_PIN. An archive
works without Git metadata.

| Command | Result under CARGO_TARGET_DIR/ks-build |
|---|---|
| `./check.sh` | evidence.json after the complete Rust, Lean, K, Wasm, fault and integration checks |
| `env -u RUST_TREE ./check.sh build` | abi/libstyle.a and style.wasm without a Rust checkout |
| `./check.sh bench` | baseline.json with the nine timing samples |

These commands leave tracked files unchanged. The committed evidence
and baseline are snapshots copied from completed runs. The lead runs
KS_JOINED_CHECK=1 in a disposable copy for a smaller group replay.
Release Cargo tests and timing disable LTO. Cargo resolves dependencies
offline from the lock file.

The signed-zero probe compiles with rustc -O and checks both orders of
each pair for min and max. K tests both target policies. Floating-point
results compare by NaN class and otherwise by bits, including signed
zeros. Tests for internal storage also check the raw sign and quiet
payload when transporting a NaN. Raw Vec2 and relative components
cross the interface without arithmetic.

The normal run also links the actual K basis export to the host Rust
probe. Set `KS_ANDROID_EMULATOR` to an Android SDK emulator directory
to additionally run the freestanding ARM64 probe on QEMU virt with
a Cortex-A57 CPU. This optional Linux cross-check uses rustc's
aarch64-linux-android core, Clang with aarch64-linux-gnu headers,
ld.lld and llvm-objcopy. It compiles the C emitted by the same
Lean-checked K build, runs Rust and K in the same guest and checks
all 96 returned bytes. The guest uses no Android services. The
report records native and emulated runs separately.

The driver verifies the current [sweep inputs](oracle/sweep-inputs.json)
including the vendor content and all joined storage sources. The
[sweep table](oracle/sweeps.tsv) distinguishes new runs from retained
results for unchanged modules. Recheck a changed module from the style
root. For example, the field replay uses the following command.

```sh
kmutate storage/fields.lsrk --root . --max 40 --jobs 2 \
  --fast 'python3 -B storage/oracle/fast.py fields' \
  --run 'python3 -B storage/oracle/run.py' \
  --out "$CARGO_TARGET_DIR/fields.tsv"
```

Record survivors and their tests or equivalence before refreshing the
manifest with `python3 -B storage/oracle/footprint.py`. The fast command
selects each module's fixtures and dependencies from the normal group
replay. The full command also checks the inherited-index precondition.
The lead maintains a [separate inventory](../oracle/sweeps.tsv) for
the parser, generator and error modules. The group reruns their
permanent negative cases in the foundations stage.

## Scaffolding

There are 1,340 lines of Rust adapter fragments and their assembler,
including the typed field conversions in oracle/loans.inc. The Rust
oracle and comparison helpers have 853 lines. Other group scaffolding
includes 590 K test lines, 1,355 Python lines, 182 JavaScript lines,
24 assembly lines and 22 shell lines. These counts exclude generated
bindings, vectors and evidence. The reused parent oracle has 1,340
lines in adapter/, another 2,931 lines of Rust and includes, 1,680
lines of Python and 1,272 lines of K fixtures. Other groups account
for their own adapters. All scaffolding is excluded from the ported
source totals.
