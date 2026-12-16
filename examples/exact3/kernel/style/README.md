# exact-kernel-style in Laser K

Experimental port against Exact3 fa6a2bcc. [Aggregate coverage](aggregate.csv) and
the group ledgers listed in [GROUPS.tsv](GROUPS.tsv) track implemented
behavior. See [shared exports](EXPORTS.md), [remaining dependencies](SEAMS.tsv)
and [provider requests](NEEDS.md). This table specifies the intended interface, including
pending calls. The [plan](PLAN.md) assigns each state transition, publisher and
release. Rust retains all unported bodies and remains the test oracle. Run
`./check.sh` from this directory for evidence and `./check.sh bench` for
the paired baseline. Supply LASER (path to the pinned executable), LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE (Exact3 at the pin).
Set LASER_PIN or K_PIN to the compiler revision. The local repository
must have the commit. Set EXACT3_PIN and RUSTUP_TOOLCHAIN for Rust comparisons.
The check uses Python 3, Cargo offline, LLVM ar, clang, wasm-ld and Node.
Use `./check.sh build` with only the compiler and output variables for the
native library and Wasm without Rust sources. Look in
`$CARGO_TARGET_DIR/ks-build/` for the archive, generated bindings and Wasm.
The benchmark requires Darwin time with -l for RSS.

## Shared operations

The [callback index](shared/callbacks.tsv) maps each shared
operation to its selector and public K function. See the
[group imports](LEAD-NOTES.md#named-callback-imports) for call sites. [Shared exports](EXPORTS.md)
specifies inputs, retention and failure behavior. A published operation
is available for import. Check each group's ledger for actual use in
the Rust overlay. The remaining provider requests are in [NEEDS.md](NEEDS.md).

## Reading the interface

Rows identify the defining source under src/ without .rs. Methods and
counterparts are in the same order. A module maps to its file prefix.
An alias uses its provider's implementation, including all exports under
the generated schema glob. The generated storage API includes schema.rs
from the pinned build. Public fields and variants in parentheses map in
order to the corresponding record fields, tag and payload or schema row
by ID. Style-specific enums use declaration order except where wire tags
are explicit. Shared scalar records live in types.lsrk. Text and arrays
use owner-local spans. Closed traits use functions specialized by receiver.
Clone retains owned children, Drop releases them and copyable values travel
by value. Equality and hashing follow the declared fields and Rust numeric
semantics. Debug and Display write into caller storage. A Default constructor
is ks_ plus the snake-case type name and _default. Conversion from each
source type is ks_ plus the target name, _from_ and the source type.
Generated accessors select the schema field by ID. For duplicate method
names on different types in different modules, qualify the type with its
file prefix after ks_. No adapter logic earns file credit.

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
| props | `PropValue` (`Str`, `Bool`, `Int`, `Float`) | `KsPropValue` | node or decoration owner |
| props | `PropList` | `KsPropList` | node or decoration owner |
| props | `PropValue::kind`, `PropValue::as_str`, `PropValue::as_bool`, `PropValue::as_int`, `PropValue::as_float` | `ks_prop_value_kind`, `ks_prop_value_as_str`, `ks_prop_value_as_bool`, `ks_prop_value_as_int`, `ks_prop_value_as_float` | node or decoration owner |
| props | `PropList::new`, `PropList::get`, `PropList::str`, `PropList::bool`, `PropList::link` | `ks_prop_list_new`, `ks_prop_list_get`, `ks_prop_list_str`, `ks_prop_list_bool`, `ks_prop_list_link` | node or decoration owner |
| props | `PropList::heading`, `PropList::contains`, `PropList::set`, `PropList::remove`, `PropList::iter` | `ks_prop_list_heading`, `ks_prop_list_contains`, `ks_prop_list_set`, `ks_prop_list_remove`, `ks_prop_list_iter` | node or decoration owner |
| props | `PropList::len`, `PropList::is_empty`, `PropList::clear` | `ks_prop_list_len`, `ks_prop_list_is_empty`, `ks_prop_list_clear` | node or decoration owner |
| control | `exact_schema::ControlKind` | vendor/kernel/schema exports | provider |
| control | `Choice` (`view`, `value`, `label`, `disabled`) | `KsChoice` | node or decoration owner |
| control | `Range` (`min`, `max`, `step`) | `KsRange` | node or decoration owner |
| control | `Progress` (`value`, `max`) | `KsProgress` | node or decoration owner |
| control | `control_kind`, `default_control_size`, `is_option_node`, `option_label`, `text_maxlength` | `ks_control_control_kind`, `ks_control_default_control_size`, `ks_control_is_option_node`, `ks_control_option_label`, `ks_control_text_maxlength` | node or decoration owner |
| control | `limit_text` | `ks_control_limit_text` | node or decoration owner |
| control | `Range::of`, `Range::sanitize`, `Range::shown` | `ks_range_of`, `ks_range_sanitize`, `ks_range_shown` | node or decoration owner |
| control | `Progress::of`, `Progress::fraction` | `ks_progress_of`, `ks_progress_fraction` | node or decoration owner |
| decorations | `Range` (`start`, `end`) | `KsDecorationsRange` | node or decoration owner |
| decorations | `Span` (`name`, `range`) | `KsDecorationSpan` | node or decoration owner |
| decorations | `Decorations` (`value`, `spans`) | `KsDecorations` | node or decoration owner |
| decorations | `Resolved` (`provisional`, `spans`) | `KsResolved` | node or decoration owner |
| decorations | `Edit` (`start`, `old_end`, `new_end`) | `KsSpanEdit` | node or decoration owner |
| decorations | `Range::clamped` | `ks_range_clamped` | node or decoration owner |
| decorations | `Edit::between`, `Edit::boundary` | `ks_edit_between`, `ks_edit_boundary` | node or decoration owner |
| decorations | `Decorations::resolve` | `ks_decorations_resolve` | node or decoration owner |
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
| generated | `InheritedStyle::new`, `InheritedStyle::copy_rows`, `InheritedStyle::changed_mask` | `ks_inherited_style_new`, `ks_inherited_style_copy_rows`, `ks_inherited_style_changed_mask` | schema and snapshot |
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
| style/env | `Edge` (`Top`, `Right`, `Bottom`, `Left`) | `u32 tag` | environment |
| style/env | `Region` (`SafeAreaCorners`, `LayoutMargins`, `LayoutMarginsCorners`, `ReadableContent`, `ReadableContentCorners`) | `u32 tag` | environment |
| style/env | `SegmentVar` (`Width`, `Height`, `Top`, `Left`, `Bottom`, `Right`) | `u32 tag` | environment |
| style/env | `Rect` (`x`, `y`, `width`, `height`) | `KsRect` | environment |
| style/env | `TitleBarVar` (`X`, `Y`, `Width`, `Height`) | `u32 tag` | environment |
| style/env | `Env` (`top`, `right`, `bottom`, `left`, `cols`, `rows`, `segments`, `viewport_width`, `viewport_height`, `cell_borders`, `border_scale`, `cell_spaces`, `control_text_styles`, `button_fonts`, `screen`, `regions`, `titlebar_area`, `root_font_size`, `root_local`, `local`) | `KsEnv` | environment |
| style/env | `EnvRefusal` (`IndexCount`, `IndexForm`, `IndexRange`, `UnknownVariable`, `Unlinked`) | `u32 tag` | environment |
| style/env | `Edge::ALL`, `Edge::name`, `Edge::from_name`, `Edge::from_index` | `ks_edge_all`, `ks_edge_name`, `ks_edge_from_name`, `ks_edge_from_index` | environment |
| style/env | `Region::ALL`, `Region::prefix`, `Region::from_index`, `Region::from_name` | `ks_region_all`, `ks_region_prefix`, `ks_region_from_index`, `ks_region_from_name` | environment |
| style/env | `SegmentVar::ALL`, `SegmentVar::MAX_INDEX`, `SegmentVar::name`, `SegmentVar::from_name`, `SegmentVar::from_index` | `ks_segment_var_all`, `ks_segment_var_max_index`, `ks_segment_var_name`, `ks_segment_var_from_name`, `ks_segment_var_from_index` | environment |
| style/env | `SegmentVar::of` | `ks_segment_var_of` | environment |
| style/env | `Rect::new`, `Rect::is_finite` | `ks_rect_new`, `ks_rect_is_finite` | environment |
| style/env | `TitleBarVar::ALL`, `TitleBarVar::PREFIX`, `TitleBarVar::name`, `TitleBarVar::from_name`, `TitleBarVar::from_index` | `ks_title_bar_var_all`, `ks_title_bar_var_prefix`, `ks_title_bar_var_name`, `ks_title_bar_var_from_name`, `ks_title_bar_var_from_index` | environment |
| style/env | `TitleBarVar::of` | `ks_title_bar_var_of` | environment |
| style/env | `Env::new`, `Env::local_inset`, `Env::root_inset`, `Env::inset`, `Env::region_inset` | `ks_env_new`, `ks_env_local_inset`, `ks_env_root_inset`, `ks_env_inset`, `ks_env_region_inset` | environment |
| style/env | `Env::is_finite`, `Env::segments_consistent`, `Env::segment`, `Env::with_segments`, `Env::with_cell_borders` | `ks_env_is_finite`, `ks_env_segments_consistent`, `ks_env_segment`, `ks_env_with_segments`, `ks_env_with_cell_borders` | environment |
| style/env | `Env::with_cell_spaces`, `Env::with_screen`, `Env::with_regions`, `Env::with_titlebar_area`, `Env::titlebar` | `ks_env_with_cell_spaces`, `ks_env_with_screen`, `ks_env_with_regions`, `ks_env_with_titlebar_area`, `ks_env_titlebar` | environment |
| style/env | `Env::with_insets`, `Env::with_viewport` | `ks_env_with_insets`, `ks_env_with_viewport` | environment |
| style/env | `EnvRefusal::reason` | `ks_env_refusal_reason` | environment |
| style/env | `link`, `linked`, `css`, `ENV_NAMES`, `LOCAL_PREFIX` | `ks_style_env_link`, `ks_style_env_linked`, `ks_style_env_css`, `ks_style_env_env_names`, `ks_style_env_local_prefix` | environment |
| style/env | `KEYBOARD_BOTTOM`, `reads_local_region`, `parse`, `browser_css`, `uses_env` | `ks_style_env_keyboard_bottom`, `ks_style_env_reads_local_region`, `ks_style_env_parse`, `ks_style_env_browser_css`, `ks_style_env_uses_env` | environment |
| style/env | `root_font_readers`, `enable_strict_local_insets` | `ks_style_env_root_font_readers`, `ks_style_env_enable_strict_local_insets` | environment |
| style/cells | `COLUMN`, `ROW`, `border`, `space`, `gap` | `ks_style_cells_column`, `ks_style_cells_row`, `ks_style_cells_border`, `ks_style_cells_space`, `ks_style_cells_gap` | environment |
| style/cells | `parse`, `of` | `ks_style_cells_parse`, `ks_style_cells_of` | environment |
| style/cells | `Dimension::spaced` | `ks_dimension_spaced` | environment |
| style/intern | `Table` | `KsInternIndex` | comparison table |
| style/intern | `Value` (`id`, `key`, `value`) | `KsInternEntry` | comparison table |
| style/intern | `Table::new`, `Table::intern`, `Table::get` | `ks_table_new`, `ks_table_intern`, `ks_table_get` | comparison table |
| style/calc/mod | `parse::nonnegative_row` | alias of defining row | provider |
| style/calc/mod | `parse::{parse, Refused}` | alias of defining row | provider |
| style/calc/mod | `ContainerUnit` (`Cqw`, `Cqh`, `Cqi`, `Cqb`, `Cqmin`, `Cqmax`) | `u32 tag` | comparison table |
| style/calc/mod | `Unit` (`Number`, `Percent`, `Px`, `Viewport`, `Container`, `Rem`) | `u32 unit tag + argument` | comparison table |
| style/calc/mod | `EnvTerm` (`Inset`, `Segment`, `Region`, `TitleBar`, `Local`, `LocalRegion`, `KeyboardBottom`) | `KsEnvTerm` | comparison table |
| style/calc/mod | `Node` (`Value`, `Env`, `Sum`, `Product`, `Negate`, `Invert`, `Min`, `Max`, `Clamp`) | `KsCalcNode` | comparison table |
| style/calc/mod | `Comparison` | `KsComparison` | comparison table |
| style/calc/mod | `MAX_VALUES`, `MAX_DEPTH`, `narrow` | `ks_style_calc_max_values`, `ks_style_calc_max_depth`, `ks_style_calc_narrow` | comparison table |
| style/calc/mod | `ContainerUnit::parse` | `ks_container_unit_parse` | comparison table |
| style/calc/mod | `Node::value` | `ks_node_value` | comparison table |
| style/calc/mod | `Comparison::from_css`, `Comparison::identity`, `Comparison::value`, `Comparison::wide`, `Comparison::node` | `ks_comparison_from_css`, `ks_comparison_identity`, `ks_comparison_value`, `ks_comparison_wide`, `ks_comparison_node` | comparison table |
| style/calc/mod | `Comparison::owner_expression`, `Comparison::resolve_substituted`, `Comparison::substituted`, `Comparison::css`, `Comparison::reads` | `ks_comparison_owner_expression`, `ks_comparison_resolve_substituted`, `ks_comparison_substituted`, `ks_comparison_css`, `ks_comparison_reads` | comparison table |
| style/calc/mod | `Comparison::encode`, `Comparison::decode`, `Comparison::reads_local`, `Comparison::reads_local_edge`, `Comparison::localized` | `ks_comparison_encode`, `ks_comparison_decode`, `ks_comparison_reads_local`, `ks_comparison_reads_local_edge`, `ks_comparison_localized` | comparison table |
| style/calc/mod | `Comparison::reads_rem`, `Comparison::has_percent` | `ks_comparison_reads_rem`, `ks_comparison_has_percent` | comparison table |
| style/calc/parse | `Refused` (`Env`, `Comparison`) | `KsError` | comparison table |
| style/calc/parse | `parse`, `nonnegative_row` | `ks_style_calc_parse_parse`, `ks_style_calc_parse_nonnegative_row` | comparison table |
| corner | `Corner` (`Superellipse`, `AppleContinuous`) | `KsCorner` | shape snapshot |
| corner | `CornerShape` (`.0`) | `KsCornerShape` | shape snapshot |
| corner | `link`, `KEYWORDS`, `APPLE_EXTENT`, `APPLE_ON_THE_WEB`, `outline` | `ks_corner_link`, `ks_corner_keywords`, `ks_corner_apple_extent`, `ks_corner_apple_on_the_web`, `ks_corner_outline` | shape snapshot |
| corner | `inner_outline`, `apple_radius_limit` | `ks_corner_inner_outline`, `ks_corner_apple_radius_limit` | shape snapshot |
| corner | `CornerShape::parse`, `CornerShape::check`, `CornerShape::css`, `CornerShape::is_round`, `CornerShape::is_apple_continuous` | `ks_corner_shape_parse`, `ks_corner_shape_check`, `ks_corner_shape_css`, `ks_corner_shape_is_round`, `ks_corner_shape_is_apple_continuous` | shape snapshot |
| shape | `ShapeLength` (`Px`, `Percent`) | `KsShapeLength` | shape snapshot |
| shape | `ShapeRadius` (`Length`, `Closest`, `Farthest`) | `KsShapeRadius` | shape snapshot |
| shape | `BasicShape` (`None`, `Circle`, `Ellipse`, `Inset`, `Polygon`) | `KsBasicShape` | shape snapshot |
| shape | `ShapeOutside` | `KsBasicShape` | shape snapshot |
| shape | `ShapeOutside::parse`, `ShapeOutside::css`, `ShapeOutside::is_none`, `ShapeOutside::shape` | `ks_shape_outside_parse`, `ks_shape_outside_css`, `ks_shape_outside_is_none`, `ks_shape_outside_shape` | shape snapshot |
| clip | `ClipPath` | `KsClipPath` | shape snapshot |
| clip | `ClipPath::parse`, `ClipPath::rule`, `ClipPath::url`, `ClipPath::commands`, `ClipPath::css` | `ks_clip_path_parse`, `ks_clip_path_rule`, `ks_clip_path_url`, `ks_clip_path_commands`, `ks_clip_path_css` | shape snapshot |
| timeline | `exact_motion::NamedTimeline` | vendor/motion exports | provider |
| timeline | `range::{AnimationRange, Offset, RangeEdge, RangeName}` | alias of defining row | provider |
| timeline | `scroll::{reads_x, Anonymous, Scroller, TimelineName, ViewTimelineInset}` | alias of defining row | provider |
| timeline | `range`, `scroll` | module prefixes as below | defining group |
| timeline | `Axis` (`X`, `Y`) | `u32 tag` | timeline snapshot |
| timeline | `DragTimeline` (`name`, `axis`) | `KsDragTimeline` | timeline snapshot |
| timeline | `AnimationTimeline` (`.0`) | `KsAnimationTimeline` | timeline snapshot |
| timeline | `TimelineScope` (`None`, `All`, `Names`) | `KsTimelineScope` | timeline snapshot |
| timeline | `is_linked`, `link`, `CLOCK_FUNCTION` | `ks_timeline_is_linked`, `ks_timeline_link`, `ks_timeline_clock_function` | timeline snapshot |
| timeline | `DragTimeline::parse`, `DragTimeline::css` | `ks_drag_timeline_parse`, `ks_drag_timeline_css` | timeline snapshot |
| timeline | `AnimationTimeline::parse`, `AnimationTimeline::name`, `AnimationTimeline::anonymous`, `AnimationTimeline::clock`, `AnimationTimeline::css` | `ks_animation_timeline_parse`, `ks_animation_timeline_name`, `ks_animation_timeline_anonymous`, `ks_animation_timeline_clock`, `ks_animation_timeline_css` | timeline snapshot |
| timeline | `TimelineScope::parse`, `TimelineScope::css`, `TimelineScope::scopes` | `ks_timeline_scope_parse`, `ks_timeline_scope_css`, `ks_timeline_scope_scopes` | timeline snapshot |
| timeline/range | `Offset` (`Px`, `Percent`) | `KsOffset` | timeline snapshot |
| timeline/range | `RangeName` (`Cover`, `Contain`, `Entry`, `Exit`, `EntryCrossing`, `ExitCrossing`) | `u32 tag` | timeline snapshot |
| timeline/range | `RangeEdge` (`name`, `offset`) | `KsRangeEdge` | timeline snapshot |
| timeline/range | `AnimationRange` (`.0`) | `KsAnimationRange` | timeline snapshot |
| timeline/range | `Offset::along` | `ks_offset_along` | timeline snapshot |
| timeline/range | `RangeName::name`, `RangeName::offsets` | `ks_range_name_name`, `ks_range_name_offsets` | timeline snapshot |
| timeline/range | `RangeEdge::START`, `RangeEdge::END` | `ks_range_edge_start`, `ks_range_edge_end` | timeline snapshot |
| timeline/range | `AnimationRange::parse`, `AnimationRange::css`, `AnimationRange::is_finite`, `AnimationRange::lengths`, `AnimationRange::place` | `ks_animation_range_parse`, `ks_animation_range_css`, `ks_animation_range_is_finite`, `ks_animation_range_lengths`, `ks_animation_range_place` | timeline snapshot |
| timeline/scroll | `TimelineName` (`.0`) | `KsTimelineName` | timeline snapshot |
| timeline/scroll | `ViewTimelineInset` (`.0`) | `KsViewTimelineInset` | timeline snapshot |
| timeline/scroll | `Scroller` (`Nearest`, `Root`, `Itself`) | `u32 tag` | timeline snapshot |
| timeline/scroll | `Anonymous` (`Scroll`, `View`) | `KsAnonymous` | timeline snapshot |
| timeline/scroll | `TimelineName::parse`, `TimelineName::css` | `ks_timeline_name_parse`, `ks_timeline_name_css` | timeline snapshot |
| timeline/scroll | `ViewTimelineInset::parse`, `ViewTimelineInset::css`, `ViewTimelineInset::is_finite` | `ks_view_timeline_inset_parse`, `ks_view_timeline_inset_css`, `ks_view_timeline_inset_is_finite` | timeline snapshot |
| timeline/scroll | `reads_x` | `ks_timeline_scroll_reads_x` | timeline snapshot |
| style/color_parse | `Color::parse`, `Color::parse_hex` | `ks_color_parse`, `ks_color_parse_hex` | color table |
| style/profiled | `Source` (`Named`, `Icc`) | `KsSource` | color table |
| style/profiled | `ProfiledValue` (`source`, `components`, `alpha`, `text`) | `KsProfiledValue` | color table |
| style/profiled | `DeclarationScope` | `KsDeclarationScope` | color table |
| style/profiled | `declarations`, `profiled`, `parse_profiled` | `ks_style_profiled_declarations`, `ks_style_profiled_profiled`, `ks_style_profiled_parse_profiled` | color table |
| style/wide | `marks::{coloured, Colors, Settle}` | alias of defining row | provider |
| style/wide | `reclaim::{refusals, used, Batch, Holder, Keep, WideMark, GRACE, SPAN}` | alias of defining row | provider |
| style/wide | `WideValue` (`light`, `dark`, `text`, `modern`) | `KsWideValue` | color table |
| style/wide | `Lookup` | `KsValues` | color table |
| style/wide | `Values` | `KsValues` | color table |
| style/wide | `WideValue::half`, `WideValue::fallback` | `ks_wide_value_half`, `ks_wide_value_fallback` | color table |
| style/wide | `set_available`, `limited`, `wide`, `parse_written`, `parse_wide` | `ks_style_wide_set_available`, `ks_style_wide_limited`, `ks_style_wide_wide`, `ks_style_wide_parse_written`, `ks_style_wide_parse_wide` | color table |
| style/wide | `Values::of`, `Values::get` | `ks_values_of`, `ks_values_get` | color table |
| style/wide/marks | `Colors` (`colors`) | `ks_colors_*` | color table |
| style/wide/marks | `Settle` (`settle`) | `ks_settle_*` | color table |
| style/wide/marks | `coloured` | `ks_style_wide_marks_coloured` | color table |
| style/wide/reclaim | `WideMark` | `KsWideMark` | color table |
| style/wide/reclaim | `Holder` | `KsHolder` | color table |
| style/wide/reclaim | `Batch` | `KsBatch` | color table |
| style/wide/reclaim | `Keep` | `KsKeep` | color table |
| style/wide/reclaim | `GRACE`, `SPAN`, `used`, `refusals` | `ks_style_wide_reclaim_grace`, `ks_style_wide_reclaim_span`, `ks_style_wide_reclaim_used`, `ks_style_wide_reclaim_refusals` | color table |
| style/wide/reclaim | `WideMark::color`, `WideMark::slot`, `WideMark::slots`, `WideMark::union` | `ks_wide_mark_color`, `ks_wide_mark_slot`, `ks_wide_mark_slots`, `ks_wide_mark_union` | color table |
| style/wide/reclaim | `Holder::new`, `Holder::publish`, `Holder::needed` | `ks_holder_new`, `ks_holder_publish`, `ks_holder_needed` | color table |
| style/wide/reclaim | `Batch::open` | `ks_batch_open` | color table |
| style/wide/reclaim | `Keep::of` | `ks_keep_of` | color table |
| style/roles | `session::{bind, bound, generation, install, installed, overrides, set_overrides, Installed, Roles, RolesScope}` | alias of defining row | provider |
| style/roles | `Column` (`Apple`, `Neutral`) | `u32 tag` | role session |
| style/roles | `PlatformColor` (`ios`, `macos`, `web`, `fallback`, `text`) | `KsPlatformColor` | role session |
| style/roles | `LiveProperties` | `KsEntryRef` | role session |
| style/roles | `AccentScope` | `KsAccentScope` | role session |
| style/roles | `role`, `role_of`, `is_known_reference`, `is_css_system`, `set_column` | `ks_style_roles_role`, `ks_style_roles_role_of`, `ks_style_roles_is_known_reference`, `ks_style_roles_is_css_system`, `ks_style_roles_set_column` | role session |
| style/roles | `column`, `role_pair`, `role_fallback`, `reported`, `reported_generation` | `ks_style_roles_column`, `ks_style_roles_role_pair`, `ks_style_roles_role_fallback`, `ks_style_roles_reported`, `ks_style_roles_reported_generation` | role session |
| style/roles | `follows_accent`, `web_accent`, `is_tint_role`, `set_reported`, `references` | `ks_style_roles_follows_accent`, `ks_style_roles_web_accent`, `ks_style_roles_is_tint_role`, `ks_style_roles_set_reported`, `ks_style_roles_references` | role session |
| style/roles | `theme_css`, `SCHEME_COLOR`, `scheme_classes`, `theme_property`, `live_properties` | `ks_style_roles_theme_css`, `KS_STYLE_ROLES_SCHEME_COLOR`, `ks_style_roles_scheme_classes`, `ks_style_roles_theme_property`, `ks_style_roles_live_properties` | role session |
| style/roles | `scheme_color`, `overridden_canvas_text`, `tint`, `authored_accent`, `scoped_accent` | `ks_style_roles_scheme_color`, `ks_style_roles_overridden_canvas_text`, `ks_style_roles_tint`, `ks_style_roles_authored_accent`, `ks_style_roles_scoped_accent` | role session |
| style/roles | `accented`, `painted_accent`, `painted_override`, `accent`, `overridden` | `ks_style_roles_accented`, `ks_style_roles_painted_accent`, `ks_style_roles_painted_override`, `ks_style_roles_accent`, `ks_style_roles_overridden` | role session |
| style/roles | `platform`, `native_name_ok`, `intern_literals`, `parse_platform`, `reference_css` | `ks_style_roles_platform`, `ks_style_roles_native_name_ok`, `ks_style_roles_intern_literals`, `ks_style_roles_parse_platform`, `ks_style_roles_reference_css` | role session |
| style/roles | `ColorValue::themed`, `ColorValue::fallback`, `ColorValue::system_name` | `ks_color_value_themed`, `ks_color_value_fallback`, `ks_color_value_system_name` | role session |
| style/roles/session | `Roles` | `KsRoles` | role session |
| style/roles/session | `RolesScope` | `KsRolesScope` | role session |
| style/roles/session | `Installed` | `KsInstalled` | role session |
| style/roles/session | `Roles::new`, `Roles::overrides`, `Roles::generation`, `Roles::set` | `ks_roles_new`, `ks_roles_overrides`, `ks_roles_generation`, `ks_roles_set` | role session |
| style/roles/session | `bound`, `installed`, `bind`, `install`, `overrides` | `ks_style_roles_session_bound`, `ks_style_roles_session_installed`, `ks_style_roles_session_bind`, `ks_style_roles_session_install`, `ks_style_roles_session_overrides` | role session |
| style/roles/session | `generation`, `set_overrides` | `ks_style_roles_session_generation`, `ks_style_roles_session_set_overrides` | role session |
| style/roles/session | `Installed::new`, `Installed::roles`, `Installed::install`, `Installed::uninstall` | `ks_installed_new`, `ks_installed_roles`, `ks_installed_install`, `ks_installed_uninstall` | role session |
| style/grid | `GridTrackMin` (`Points`, `Percent`, `Calc`, `Auto`, `MinContent`, `MaxContent`) | `KsGridBreadth` | grid snapshot |
| style/grid | `GridTrackMax` (`Fr`, `Points`, `Percent`, `Calc`, `Auto`, `MinContent`, `MaxContent`) | `KsGridBreadth` | grid snapshot |
| style/grid | `GridFitContent` (`Points`, `Percent`) | `KsGridBreadth` | grid snapshot |
| style/grid | `GridTrack` (`Fr`, `Points`, `Percent`, `Calc`, `Auto`, `MinContent`, `MaxContent`, `FitContent`, `MinMax`) | `KsGridTrack` | grid snapshot |
| style/grid | `GridRepeatCount` (`Count`, `AutoFill`, `AutoFit`) | `KsGridRepeatCount` | grid snapshot |
| style/grid | `GridRepeat` (`count`, `tracks`, `line_names`) | `KsGridRepeat` | grid snapshot |
| style/grid | `GridTrackComponent` (`Single`, `Repeat`) | `KsGridTrackComponent` | grid snapshot |
| style/grid | `GridTracks` | `KsGridTracks` | grid snapshot |
| style/grid | `GridLine` (`Auto`, `Line`, `NamedLine`, `Span`, `NamedSpan`) | `KsGridLine` | grid snapshot |
| style/grid | `GridPlacement` (`start`, `end`) | `KsGridPlacement` | grid snapshot |
| style/grid | `link` | `ks_style_grid_link` | grid snapshot |
| style/grid | `GridTracks::from_tracks`, `GridTracks::parse`, `GridTracks::parse_wire`, `GridTracks::css`, `GridTracks::storage_len` | `ks_grid_tracks_from_tracks`, `ks_grid_tracks_parse`, `ks_grid_tracks_parse_wire`, `ks_grid_tracks_css`, `ks_grid_tracks_storage_len` | grid snapshot |
| style/grid | `GridTracks::is_finite`, `GridTracks::is_valid`, `GridTracks::reads_rem`, `GridTracks::equal`, `GridTracks::components` | `ks_grid_tracks_is_finite`, `ks_grid_tracks_is_valid`, `ks_grid_tracks_reads_rem`, `ks_grid_tracks_equal`, `ks_grid_tracks_components` | grid snapshot |
| style/grid | `GridTracks::line_names` | `ks_grid_tracks_line_names` | grid snapshot |
| style/grid | `GridLine::is_valid` | `ks_grid_line_is_valid` | grid snapshot |
| style/grid | `GridPlacement::parse`, `GridPlacement::from_lines`, `GridPlacement::css`, `GridPlacement::is_valid` | `ks_grid_placement_parse`, `ks_grid_placement_from_lines`, `ks_grid_placement_css`, `ks_grid_placement_is_valid` | grid snapshot |
| svg/mod | `length::{Length, Viewport}` | alias of defining row | provider |
| svg/mod | `path::{parse_d, parse_d_motion, parse_d_whole, parse_points, Path, Seg}` | alias of defining row | provider |
| svg/mod | `shape::{circle, dash_scale, ellipse, geometry, view_box, view_box_transform, ViewBox}` | alias of defining row | provider |
| svg/mod | `transform::{Affine, TransformList, TransformOrigin}` | alias of defining row | provider |
| svg/mod | `filter`, `length`, `path`, `shape`, `transform` | module prefixes as below | defining group |
| svg/mod | `Paint` (`None`, `CurrentColor`, `Color`, `Url`) | `KsPaint` | SVG snapshot |
| svg/mod | `PaintFallback` (`Default`, `None`, `CurrentColor`, `Color`) | `KsPaintFallback` | SVG snapshot |
| svg/mod | `PaintOrder` (`.0`) | `KsPaintOrder` | SVG snapshot |
| svg/mod | `MarkerRef` (`.0`) | `KsMarkerRef` | SVG snapshot |
| svg/mod | `DashArray` (`.0`) | `KsDashArray` | SVG snapshot |
| svg/mod | `Paint::BLACK`, `Paint::WHITE`, `Paint::parse`, `Paint::css`, `Paint::wire` | `ks_paint_black`, `ks_paint_white`, `ks_paint_parse`, `ks_paint_css`, `ks_paint_wire` | SVG snapshot |
| svg/mod | `Paint::fallback`, `Paint::resolve` | `ks_paint_fallback`, `ks_paint_resolve` | SVG snapshot |
| svg/mod | `PaintOrder::parse`, `PaintOrder::css` | `ks_paint_order_parse`, `ks_paint_order_css` | SVG snapshot |
| svg/mod | `MarkerRef::parse`, `MarkerRef::css`, `MarkerRef::url` | `ks_marker_ref_parse`, `ks_marker_ref_css`, `ks_marker_ref_url` | SVG snapshot |
| svg/mod | `DashArray::MAX`, `DashArray::parse`, `DashArray::css`, `DashArray::pattern` | `ks_dash_array_max`, `ks_dash_array_parse`, `ks_dash_array_css`, `ks_dash_array_pattern` | SVG snapshot |
| svg/filter | `FilterFn` (`Url`, `Blur`, `Brightness`, `Contrast`, `DropShadow`, `Grayscale`, `HueRotate`, `Invert`, `Opacity`, `Saturate`, `Sepia`) | `KsFilterFn` | SVG snapshot |
| svg/filter | `FilterList` (`.0`) | `KsFilterList` | SVG snapshot |
| svg/filter | `FilterList::parse`, `FilterList::css`, `FilterList::wire`, `FilterList::is_finite`, `FilterList::is_none` | `ks_filter_list_parse`, `ks_filter_list_css`, `ks_filter_list_wire`, `ks_filter_list_is_finite`, `ks_filter_list_is_none` | SVG snapshot |
| svg/length | `AttributeLength` (`list`, `keywords`) | `KsAttributeLength` | SVG snapshot |
| svg/length | `Length` (`Units`, `Percent`) | `KsSvgLength` | SVG snapshot |
| svg/length | `Viewport` (`env`, `width`, `height`) | `KsViewport` | SVG snapshot |
| svg/length | `ATTRIBUTE_LENGTH_DIAGNOSTIC`, `prop` | `ks_svg_length_attribute_length_diagnostic`, `ks_svg_length_prop` | SVG snapshot |
| svg/length | `AttributeLength::of`, `AttributeLength::accepts` | `ks_attribute_length_of`, `ks_attribute_length_accepts` | SVG snapshot |
| svg/length | `Length::ZERO`, `Length::ABSOLUTE_UNITS`, `Length::parse`, `Length::resolve`, `Length::dimension` | `ks_length_zero`, `ks_length_absolute_units`, `ks_length_parse`, `ks_length_resolve`, `ks_length_dimension` | SVG snapshot |
| svg/length | `Viewport::diagonal`, `Viewport::x`, `Viewport::y`, `Viewport::d`, `Viewport::coord` | `ks_viewport_diagonal`, `ks_viewport_x`, `ks_viewport_y`, `ks_viewport_d`, `ks_viewport_coord` | SVG snapshot |
| svg/length | `Viewport::resolve` | `ks_viewport_resolve` | SVG snapshot |
| svg/path | `exact_svg_parse::path::{parse_d, parse_d_authored, parse_d_commands, parse_d_whole, parse_points, Path, Seg}` | vendor/svg-parse exports | provider |
| svg/path | `parse_d_motion` | `ks_svg_path_parse_d_motion` | SVG snapshot |
| svg/shape | `exact_svg_parse::view_box::{view_box_transform, ViewBox}` | vendor/svg-parse exports | provider |
| svg/shape | `geometry`, `ellipse`, `circle`, `dash_scale`, `view_box` | `ks_svg_shape_geometry`, `ks_svg_shape_ellipse`, `ks_svg_shape_circle`, `ks_svg_shape_dash_scale`, `ks_svg_shape_view_box` | SVG snapshot |
| svg/transform | `exact_svg_parse::transform::{apply, invert, is_identity, mul, rotate, scale, translate, Affine, TransformFn, TransformList, IDENTITY}` | vendor/svg-parse exports | provider |
| svg/transform | `TransformOrigin` (`x`, `y`) | `KsTransformOrigin` | SVG snapshot |
| svg/transform | `TransformOrigin::SVG`, `TransformOrigin::parse`, `TransformOrigin::css`, `TransformOrigin::is_finite`, `TransformOrigin::resolve` | `ks_transform_origin_svg`, `ks_transform_origin_parse`, `ks_transform_origin_css`, `ks_transform_origin_is_finite`, `ks_transform_origin_resolve` | SVG snapshot |
| svg/transform | `TransformOrigin::centred`, `TransformOrigin::point` | `ks_transform_origin_centred`, `ks_transform_origin_point` | SVG snapshot |
| gradient | `crate::style::wide::Lookup` | alias of defining row | provider |
| gradient | `BackgroundImage` | `KsBackgroundImage` | gradient snapshot |
| gradient | `Gradient` (`repeating`, `kind`, `stops`, `interpolation`) | `KsGradient` | gradient snapshot |
| gradient | `Stop` (`color`, `at`, `unit`) | `KsStop` | gradient snapshot |
| gradient | `StopUnit` (`Percent`, `Px`, `Auto`) | `u32 tag` | gradient snapshot |
| gradient | `GradientKind` (`Linear`, `Conic`, `Radial`) | `KsGradientKind` | gradient snapshot |
| gradient | `Direction` (`Angle`, `Corner`) | `KsDirection` | gradient snapshot |
| gradient | `Extent` (`ClosestSide`, `ClosestCorner`, `FarthestSide`, `FarthestCorner`) | `u32 tag` | gradient snapshot |
| gradient | `RadialSize` (`Extent`, `Radii`) | `KsRadialSize` | gradient snapshot |
| gradient | `Length` (`Px`, `Percent`) | `KsGradientLength` | gradient snapshot |
| gradient | `Geometry` (`Linear`, `Conic`, `Radial`) | `KsGeometry` | gradient snapshot |
| gradient | `ColorText` (`Css`, `Wire`) | `u32 tag` | gradient snapshot |
| gradient | `MAX_STOPS`, `MAX_LAYERS`, `link`, `refused_function`, `Gradient::wire` | `ks_gradient_max_stops`, `ks_gradient_max_layers`, `ks_gradient_link`, `ks_gradient_refused_function`, `ks_gradient_wire` | gradient snapshot |
| gradient | `Gradient::css`, `Gradient::is_scheme_aware`, `Gradient::resolved`, `Gradient::resolved_with`, `Gradient::interpolation` | `ks_gradient_css`, `ks_gradient_is_scheme_aware`, `ks_gradient_resolved`, `ks_gradient_resolved_with`, `ks_gradient_interpolation` | gradient snapshot |
| gradient | `Gradient::interpolated`, `Gradient::geometry`, `premultiplied_ramp`, `REFUSED`, `color_css` | `ks_gradient_interpolated`, `ks_gradient_geometry`, `ks_gradient_premultiplied_ramp`, `ks_gradient_refused`, `ks_gradient_color_css` | gradient snapshot |
| gradient | `color_text`, `split_top` | `ks_gradient_color_text`, `ks_gradient_split_top` | gradient snapshot |
| gradient | `Direction::axis` | `ks_direction_axis` | gradient snapshot |
| gradient | `BackgroundImage::parse`, `BackgroundImage::check`, `BackgroundImage::check_mask`, `BackgroundImage::gradient`, `BackgroundImage::layers` | `ks_background_image_parse`, `ks_background_image_check`, `ks_background_image_check_mask`, `ks_background_image_gradient`, `ks_background_image_layers` | gradient snapshot |
| gradient | `BackgroundImage::css`, `BackgroundImage::wire` | `ks_background_image_css`, `ks_background_image_wire` | gradient snapshot |
| gradient/placed | `Gradient::needs_box`, `Gradient::placed`, `Gradient::placed_with` | `ks_gradient_needs_box`, `ks_gradient_placed`, `ks_gradient_placed_with` | gradient snapshot |
| style/backdrop | `BackdropOp` (`Blur`, `Saturate`) | `KsBackdropOp` | effect snapshot |
| style/backdrop | `BackdropFilter` (`.0`) | `KsBackdropFilter` | effect snapshot |
| style/backdrop | `BackdropFilter::parse`, `BackdropFilter::check`, `BackdropFilter::is_none`, `BackdropFilter::css`, `BackdropFilter::is_finite` | `ks_backdrop_filter_parse`, `ks_backdrop_filter_check`, `ks_backdrop_filter_is_none`, `ks_backdrop_filter_css`, `ks_backdrop_filter_is_finite` | effect snapshot |
| style/backdrop | `link` | `ks_style_backdrop_link` | effect snapshot |
| style/border | `StyleProps::border_widths`, `StyleProps::border_widths_in`, `StyleProps::border_colors` | `ks_style_props_border_widths`, `ks_style_props_border_widths_in`, `ks_style_props_border_colors` | effect snapshot |
| style/border | `inset_color` | `ks_style_border_inset_color` | effect snapshot |
| style/effects | `Effects` | `KsGrammar` | effect snapshot |
| style/effects | `link`, `parse` | `ks_style_effects_link`, `ks_style_effects_parse` | effect snapshot |
| style/shadow | `BoxShadows` (`.0`) | `KsBoxShadows` | effect snapshot |
| style/shadow | `BoxShadow` (`color`, `offset`, `blur`, `spread`, `inset`) | `KsBoxShadow` | effect snapshot |
| style/shadow | `TextShadow` | `KsTextShadow` | effect snapshot |
| style/shadow | `GlyphShadow` (`color`, `offset`, `blur`) | `KsGlyphShadow` | effect snapshot |
| style/shadow | `link`, `MAX_SHADOWS` | `ks_style_shadow_link`, `ks_style_shadow_max_shadows` | effect snapshot |
| style/shadow | `BoxShadows::parse`, `BoxShadows::check`, `BoxShadows::shadows`, `BoxShadows::css`, `BoxShadows::wire` | `ks_box_shadows_parse`, `ks_box_shadows_check`, `ks_box_shadows_shadows`, `ks_box_shadows_css`, `ks_box_shadows_wire` | effect snapshot |
| style/shadow | `TextShadow::parse`, `TextShadow::check`, `TextShadow::shadow`, `TextShadow::css`, `TextShadow::wire` | `ks_text_shadow_parse`, `ks_text_shadow_check`, `ks_text_shadow_shadow`, `ks_text_shadow_css`, `ks_text_shadow_wire` | effect snapshot |
| style/space | `RotateAxis` (`.0`) | `KsRotateAxis` | effect snapshot |
| style/space | `link`, `rotate`, `translate`, `translate_z`, `perspective` | `ks_style_space_link`, `ks_style_space_rotate`, `ks_style_space_translate`, `ks_style_space_translate_z`, `ks_style_space_perspective` | effect snapshot |
| style/space | `font_stretch`, `f32_row` | `ks_style_space_font_stretch`, `ks_style_space_f32_row` | effect snapshot |
| style/space | `RotateAxis::parse`, `RotateAxis::css`, `RotateAxis::is_3d` | `ks_rotate_axis_parse`, `ks_rotate_axis_css`, `ks_rotate_axis_is_3d` | effect snapshot |
| style/stroke | `link`, `parse` | `ks_style_stroke_link`, `ks_style_stroke_parse` | effect snapshot |
| style/symbols | `SymbolPalette` (`.0`) | `KsSymbolPalette` | effect snapshot |
| style/symbols | `link` | `ks_style_symbols_link` | effect snapshot |
| style/symbols | `SymbolPalette::parse`, `SymbolPalette::css`, `SymbolPalette::wire` | `ks_symbol_palette_parse`, `ks_symbol_palette_css`, `ks_symbol_palette_wire` | effect snapshot |
| mono_text | `exact_schema::text::{FontEdges, InlineBox, InlineEdges, Markup, MarkupAtoms, Paragraph, SymbolRequest, TextEdges, TextMetrics, TextRun, TextStyle}` | vendor/kernel/schema exports | provider |
| mono_text | `exact_schema::AxisOffer` | vendor/kernel/schema exports | provider |
| mono_text | `FromStyleRows` (`from_style`, `from_rows`) | `ks_from_style_rows_*` | text snapshot |
| mono_text | `Monospace` (`advance_em`, `line_height_em`, `baseline_frac`) | `KsMonospace` | text snapshot |
| mono_text | `Monospace::measure` | `ks_monospace_measure` | text snapshot |
| style/features | `exact_schema::FontFeatures` | vendor/kernel/schema exports | provider |
| style/variations | `exact_schema::FontVariations` | vendor/kernel/schema exports | provider |
| style/snap | `exact_schema::SnapAlign` | vendor/kernel/schema exports | provider |
| style/metrics | `crate::generated::MetricValue` | alias of defining row | provider |
| style/metrics | `exact_schema::metrics::{length_in, named, number_in, value, Column}` | vendor/kernel/schema exports | provider |
| style/metrics | `set_column`, `column`, `length`, `number`, `text` | `ks_style_metrics_set_column`, `ks_style_metrics_column`, `ks_style_metrics_length`, `ks_style_metrics_number`, `ks_style_metrics_text` | theme or relative rows |
| style/metrics | `of`, `as_written` | `ks_style_metrics_of`, `ks_style_metrics_as_written` | theme or relative rows |
| style/theme | `typeface` | module prefixes as below | defining group |
| style/theme | `Table` | `KsSpan` | theme or relative rows |
| style/theme | `Entry` (`name`, `value`, `role`, `kind`, `varies`) | `KsThemeEntry` | theme or relative rows |
| style/theme | `Kind` (`Color`, `Length`, `Number`, `BoxShadow`, `TextShadow`, `Type`, `Family`) | `u32 tag` | theme or relative rows |
| style/theme | `ThemeScope` | `KsThemeScope` | theme or relative rows |
| style/theme | `Kind::of` | `ks_kind_of` | theme or relative rows |
| style/theme | `take_named`, `recorded`, `name_bit`, `table`, `kinded` | `ks_style_theme_take_named`, `ks_style_theme_recorded`, `ks_style_theme_name_bit`, `ks_style_theme_table`, `ks_style_theme_kinded` | theme or relative rows |
| style/theme | `names`, `bound`, `bind`, `declarations`, `declared` | `ks_style_theme_names`, `ks_style_theme_bound`, `ks_style_theme_bind`, `ks_style_theme_declarations`, `ks_style_theme_declared` | theme or relative rows |
| style/theme | `measure`, `math_with`, `admits`, `measured`, `resolved` | `ks_style_theme_measure`, `ks_style_theme_math_with`, `ks_style_theme_admits`, `ks_style_theme_measured`, `ks_style_theme_resolved` | theme or relative rows |
| style/theme/typeface | `TypeParts` (`style`, `weight`, `size`, `leading`, `family`) | `KsTypeParts` | theme or relative rows |
| style/theme/typeface | `parts`, `admits_type`, `part`, `family`, `entry` | `ks_style_theme_typeface_parts`, `ks_style_theme_typeface_admits_type`, `ks_style_theme_typeface_part`, `ks_style_theme_typeface_family`, `ks_style_theme_typeface_entry` | theme or relative rows |
| style/theme/typeface | `family_members`, `family_key_of`, `family_key` | `ks_style_theme_typeface_family_members`, `ks_style_theme_typeface_family_key_of`, `ks_style_theme_typeface_family_key` | theme or relative rows |
| style/scale | `crate::generated::{ScaleCell, ScaleRow, ScaleSource, ScaleValue, SCALE}` | alias of defining row | provider |
| style/scale | `RADIUS_FULL`, `names`, `row`, `is_base`, `cell` | `ks_style_scale_radius_full`, `ks_style_scale_names`, `ks_style_scale_row`, `ks_style_scale_is_base`, `ks_style_scale_cell` | theme or relative rows |
| style/scale | `of`, `css`, `text`, `named_in`, `substitute_with` | `ks_style_scale_of`, `ks_style_scale_css`, `ks_style_scale_text`, `ks_style_scale_named_in`, `ks_style_scale_substitute_with` | theme or relative rows |
| style/scale | `substitute`, `fold`, `evaluate`, `is_length_item`, `fold_lengths` | `ks_style_scale_substitute`, `ks_style_scale_fold`, `ks_style_scale_evaluate`, `ks_style_scale_is_length_item`, `ks_style_scale_fold_lengths` | theme or relative rows |
| style/scale | `COLUMNS`, `column_for`, `source` | `ks_style_scale_columns`, `ks_style_scale_column_for`, `ks_style_scale_source` | theme or relative rows |
| style/relative | `exact_schema::metrics::{column_index, ramp, text_style_size, text_style_weight}` | vendor/kernel/schema exports | provider |
| style/relative | `wire` | module prefixes as below | defining group |
| style/relative | `Unit` (`Rem`, `Viewport`, `Em`, `TextStyle`, `Hairline`, `Ramp`, `TextStyleAtMost`, `FontMath`) | `u32 unit tag + argument` | theme or relative rows |
| style/relative | `Relative` | `KsRelative` | theme or relative rows |
| style/relative | `MEDIUM`, `device_pixel`, `named_length`, `text_style`, `text_style_leading` | `ks_style_relative_medium`, `ks_style_relative_device_pixel`, `ks_style_relative_named_length`, `ks_style_relative_text_style`, `ks_style_relative_text_style_leading` | theme or relative rows |
| style/relative | `admits_relative`, `pixels_only`, `parse`, `of`, `prepare` | `ks_style_relative_admits_relative`, `ks_style_relative_pixels_only`, `ks_style_relative_parse`, `ks_style_relative_of`, `ks_style_relative_prepare` | theme or relative rows |
| style/relative | `provisional` | `ks_style_relative_provisional` | theme or relative rows |
| style/relative | `Unit::basis`, `Unit::capped_css`, `Unit::px` | `ks_unit_basis`, `ks_unit_capped_css`, `ks_unit_px` | theme or relative rows |
| style/relative | `Relative::is_empty`, `Relative::get`, `Relative::iter`, `Relative::put`, `Relative::copy` | `ks_relative_is_empty`, `ks_relative_get`, `ks_relative_iter`, `ks_relative_put`, `ks_relative_copy` | theme or relative rows |
| style/relative | `Relative::encode` | `ks_relative_encode` | theme or relative rows |
| style/relative | `StyleProps::set_resolved` | `ks_style_props_set_resolved` | theme or relative rows |
| style/relative/wire | `encode`, `decode` | `ks_style_relative_wire_encode`, `ks_style_relative_wire_decode` | theme or relative rows |
| wire/mod | `codec` | module prefixes as below | defining group |
| wire/animation | `Reader::animations` | `ks_reader_animations` | codec call |
| wire/animation | `Writer::animations` | `ks_writer_animations` | codec call |
| wire/codec | `Reader` | `KsReader` | codec call |
| wire/codec | `Writer` | `KsWriter` | codec call |
| wire/codec | `MAX_STRING_BYTES`, `align8` | `ks_wire_codec_max_string_bytes`, `ks_wire_codec_align8` | codec call |
| wire/codec | `Reader::new`, `Reader::remaining`, `Reader::position`, `Reader::is_empty`, `Reader::bytes` | `ks_reader_new`, `ks_reader_remaining`, `ks_reader_position`, `ks_reader_is_empty`, `ks_reader_bytes` | codec call |
| wire/codec | `Reader::align8`, `Reader::u8`, `Reader::u16`, `Reader::u32`, `Reader::u64` | `ks_reader_align8`, `ks_reader_u8`, `ks_reader_u16`, `ks_reader_u32`, `ks_reader_u64` | codec call |
| wire/codec | `Reader::i16`, `Reader::i32`, `Reader::i64`, `Reader::f32`, `Reader::f64` | `ks_reader_i16`, `ks_reader_i32`, `ks_reader_i64`, `ks_reader_f32`, `ks_reader_f64` | codec call |
| wire/codec | `Reader::string`, `Reader::line_height`, `Reader::dimension`, `Reader::color`, `Reader::vec2` | `ks_reader_string`, `ks_reader_line_height`, `ks_reader_dimension`, `ks_reader_color`, `ks_reader_vec2` | codec call |
| wire/codec | `Reader::color_value`, `Reader::optional_color`, `Reader::auto_i32`, `Reader::tracks`, `Reader::placement` | `ks_reader_color_value`, `ks_reader_optional_color`, `ks_reader_auto_i32`, `ks_reader_tracks`, `ks_reader_placement` | codec call |
| wire/codec | `Reader::transitions`, `Reader::style_mask` | `ks_reader_transitions`, `ks_reader_style_mask` | codec call |
| wire/codec | `Writer::new`, `Writer::len`, `Writer::is_empty`, `Writer::as_slice`, `Writer::clear` | `ks_writer_new`, `ks_writer_len`, `ks_writer_is_empty`, `ks_writer_as_slice`, `ks_writer_clear` | codec call |
| wire/codec | `Writer::into_vec`, `Writer::bytes`, `Writer::pad8`, `Writer::u8`, `Writer::u16` | `ks_writer_into_vec`, `ks_writer_bytes`, `ks_writer_pad8`, `ks_writer_u8`, `ks_writer_u16` | codec call |
| wire/codec | `Writer::u32`, `Writer::u64`, `Writer::i16`, `Writer::i32`, `Writer::i64` | `ks_writer_u32`, `ks_writer_u64`, `ks_writer_i16`, `ks_writer_i32`, `ks_writer_i64` | codec call |
| wire/codec | `Writer::f32`, `Writer::f64`, `Writer::string`, `Writer::put_u32_at`, `Writer::line_height` | `ks_writer_f32`, `ks_writer_f64`, `ks_writer_string`, `ks_writer_put_u32_at`, `ks_writer_line_height` | codec call |
| wire/codec | `Writer::dimension`, `Writer::color`, `Writer::vec2`, `Writer::color_value`, `Writer::optional_color` | `ks_writer_dimension`, `ks_writer_color`, `ks_writer_vec2`, `ks_writer_color_value`, `ks_writer_optional_color` | codec call |
| wire/codec | `Writer::auto_i32`, `Writer::tracks`, `Writer::transitions`, `Writer::placement`, `Writer::style_mask` | `ks_writer_auto_i32`, `ks_writer_tracks`, `ks_writer_transitions`, `ks_writer_placement`, `ks_writer_style_mask` | codec call |
| row_json | `row_json` | `ks_row_json_row_json` | codec call |
| style | `backdrop::{link as link_backdrop_filter, BackdropFilter, BackdropOp}` | alias of defining row | provider |
| style | `border::inset_color` | alias of defining row | provider |
| style | `crate::gradient::link as link_gradients` | alias of defining row | provider |
| style | `effects::link as link_effects` | alias of defining row | provider |
| style | `crate::corner::link as link_corners` | alias of defining row | provider |
| style | `grid::link as link_grid` | alias of defining row | provider |
| style | `grid::{GridFitContent, GridLine, GridPlacement, GridRepeat, GridRepeatCount, GridTrack, GridTrackComponent, GridTrackMax, GridTrackMin, GridTracks}` | alias of defining row | provider |
| style | `shadow::link as link_shadows` | alias of defining row | provider |
| style | `space::link as link_rotate` | alias of defining row | provider |
| style | `stroke::link as link_text_stroke` | alias of defining row | provider |
| style | `symbols::link as link_symbol_palette` | alias of defining row | provider |
| style | `calc::Comparison` | alias of defining row | provider |
| style | `env::link as link_segments` | alias of defining row | provider |
| style | `env::{uses_env, Edge, Env, EnvRefusal, Rect, Region, SegmentVar, TitleBarVar}` | alias of defining row | provider |
| style | `exact_motion::color::css::link_wide as link_wide_colors` | vendor/motion exports | provider |
| style | `viewport::ViewportUnit` | alias of defining row | provider |
| style | `features::FontFeatures` | alias of defining row | provider |
| style | `shadow::{BoxShadow, BoxShadows, GlyphShadow, TextShadow}` | alias of defining row | provider |
| style | `variations::FontVariations` | alias of defining row | provider |
| style | `exact_motion::{link_animations, Animations, Transitions}` | vendor/motion exports | provider |
| style | `effects`, `grid`, `calc`, `intern`, `env`, `cells`, `css`, `metrics`, `profiled`, `relative`, `roles`, `scale`, `sides`, `space`, `stroke`, `symbols`, `theme`, `wide`, `snap` | module prefixes as below | defining group |
| style | `IntrinsicSize` (`MinContent`, `MaxContent`, `FitContent`) | `u32 tag` | style snapshot |
| style | `Dimension` (`Auto`, `Intrinsic`, `Points`, `Percent`, `Calc`, `Env`, `Region`, `Segment`, `Viewport`, `Compare`) | `KsDimension` | style snapshot |
| style | `LineHeight` (`Normal`, `Number`, `Length`) | `KsLineHeight` | style snapshot |
| style | `Color` (`.0`) | `u32 RGBA` | style snapshot |
| style | `StyleValue` (`Number`, `Text`, `Percent`, `Auto`, `Vec2`) | `KsStyleValue` | style snapshot |
| style | `ColorValue` (`Fixed`, `LightDark`, `Role`, `Platform`, `Wide`, `Moving`, `Profiled`) | `KsColorValue` | style snapshot |
| style | `RowValue` (`LineHeight`, `ClipPath`, `ShapeOutside`, `AspectRatio`, `PositionTryFallbacks`, `DragTimeline`, `AnimationTimeline`, `AnimationRange`, `TimelineScope`, `TimelineName`, `ViewTimelineInset`, `Paint`, `DashArray`, `Transform`, `TransformOrigin`, `PaintOrder`, `Marker`, `Filter`, `BackgroundImage`, `BoxShadow`, `BackdropFilter`, `TextShadow`, `FontVariations`, `FontFeatures`, `MaskImage`, `CornerShape`, `RotateAxis`, `SymbolPalette`, `Dimension`, `Number`, `ColorValue`, `Vec2`, `Enum`, `Tracks`, `Placement`, `Transitions`, `Animations`) | `KsRowValue` | style snapshot |
| style | `Vec2` (`x`, `y`) | `KsVec2` | style snapshot |
| style | `MAX_GRID_TRACKS`, `takes_text`, `set_grid_dynamic`, `decode_grid_rows`, `encode_grid_rows` | `ks_style_max_grid_tracks`, `ks_style_takes_text`, `ks_style_set_grid_dynamic`, `ks_style_decode_grid_rows`, `ks_style_encode_grid_rows` | style snapshot |
| style | `IntrinsicSize::name` | `ks_intrinsic_size_name` | style snapshot |
| style | `Dimension::is_finite`, `Dimension::has_percent`, `Dimension::parse_calc`, `Dimension::parse_env`, `Dimension::resolve` | `ks_dimension_is_finite`, `ks_dimension_has_percent`, `ks_dimension_parse_calc`, `ks_dimension_parse_env`, `ks_dimension_resolve` | style snapshot |
| style | `Dimension::at_basis`, `Dimension::undefined_segment`, `Dimension::lp_is_zero` | `ks_dimension_at_basis`, `ks_dimension_undefined_segment`, `ks_dimension_lp_is_zero` | style snapshot |
| style | `LineHeight::resolve`, `LineHeight::is_finite`, `LineHeight::is_valid`, `LineHeight::css` | `ks_line_height_resolve`, `ks_line_height_is_finite`, `ks_line_height_is_valid`, `ks_line_height_css` | style snapshot |
| style | `Color::TRANSPARENT`, `Color::BLACK`, `Color::WHITE`, `Color::rgba`, `Color::r` | `ks_color_transparent`, `ks_color_black`, `ks_color_white`, `ks_color_rgba`, `ks_color_r` | style snapshot |
| style | `Color::g`, `Color::b`, `Color::a` | `ks_color_g`, `ks_color_b`, `ks_color_a` | style snapshot |
| style | `StyleValue::unsets`, `StyleValue::text_unsets`, `StyleValue::color_value` | `ks_style_value_unsets`, `ks_style_value_text_unsets`, `ks_style_value_color_value` | style snapshot |
| style | `ColorValue::resolve`, `ColorValue::is_scheme_aware`, `ColorValue::moving`, `ColorValue::moving_linear`, `ColorValue::parse_light_dark` | `ks_color_value_resolve`, `ks_color_value_is_scheme_aware`, `ks_color_value_moving`, `ks_color_value_moving_linear`, `ks_color_value_parse_light_dark` | style snapshot |
| style | `StyleProps::unpadded`, `StyleProps::env_resolved` | `ks_style_props_unpadded`, `ks_style_props_env_resolved` | style snapshot |
| style/css | `number_into`, `dimension_into`, `relative_into`, `text_box_edge` | `ks_style_css_number_into`, `ks_style_css_dimension_into`, `ks_style_css_relative_into`, `ks_style_css_text_box_edge` | style snapshot |
| style/sides | `FAMILIES`, `values`, `pick`, `elliptical` | `ks_style_sides_families`, `ks_style_sides_values`, `ks_style_sides_pick`, `ks_style_sides_elliptical` | style snapshot |
| style/sides | `StyleProps::inset_rows`, `StyleProps::hit_slop` | `ks_style_props_inset_rows`, `ks_style_props_hit_slop` | style snapshot |
| style/sides | `Dimension::directionless` | `ks_dimension_directionless` | style snapshot |
| style_tree | `StyleOp` (`CreateView`, `SetProp`, `SetStyle`, `SetChildren`, `AttachRoot`) | `KsStyleOp` | tree |
| style_tree | `StyleTree` | `KsStyleTree` | tree |
| style_tree | `StyleNodeRef` (`id`, `node_type`, `parent`, `is_root`, `props`, `style`) | `KsStyleNodeRef` | tree |
| style_tree | `StyleTree::new`, `StyleTree::apply`, `StyleTree::set_root_font_size`, `StyleTree::set_display_scale`, `StyleTree::set_segments` | `ks_style_tree_new`, `ks_style_tree_apply`, `ks_style_tree_set_root_font_size`, `ks_style_tree_set_display_scale`, `ks_style_tree_set_segments` | tree |
| style_tree | `StyleTree::preorder_nodes`, `StyleTree::roots`, `StyleTree::node`, `StyleTree::node_by_key`, `StyleTree::env` | `ks_style_tree_preorder_nodes`, `ks_style_tree_roots`, `ks_style_tree_node`, `ks_style_tree_node_by_key`, `ks_style_tree_env` | tree |
| style_tree | `StyleTree::env_with_root_insets`, `StyleTree::set_env`, `StyleTree::find_by_id`, `StyleTree::find_by_test_id`, `StyleTree::find_first_by_test_id` | `ks_style_tree_env_with_root_insets`, `ks_style_tree_set_env`, `ks_style_tree_find_by_id`, `ks_style_tree_find_by_test_id`, `ks_style_tree_find_first_by_test_id` | tree |
| style_tree | `StyleTree::select_choices`, `StyleTree::select_chosen` | `ks_style_tree_select_choices`, `ks_style_tree_select_chosen` | tree |
| style_tree | `StyleNodeRef::children`, `StyleNodeRef::child_nodes`, `StyleNodeRef::source_of`, `StyleNodeRef::starts`, `StyleNodeRef::says` | `ks_style_node_ref_children`, `ks_style_node_ref_child_nodes`, `ks_style_node_ref_source_of`, `ks_style_node_ref_starts`, `ks_style_node_ref_says` | tree |
| style_tree | `StyleNodeRef::computed`, `StyleNodeRef::computed_row`, `StyleNodeRef::color_scheme_dark`, `StyleNodeRef::computed_style`, `StyleNodeRef::text_color` | `ks_style_node_ref_computed`, `ks_style_node_ref_computed_row`, `ks_style_node_ref_color_scheme_dark`, `ks_style_node_ref_computed_style`, `ks_style_node_ref_text_color` | tree |
| style_tree | `StyleNodeRef::is_inline_run` | `ks_style_node_ref_is_inline_run` | tree |
| lib | `exact_schema::{apple_symbol_name, bars, confirmation, detents, safe_area, symbol_path, symbol_path_in, ControlKind, Icon, SymbolPath, SymbolSet}` | vendor/kernel/schema exports | provider |
| lib | `exact_schema::bars::{authored_row_box, authored_subtitle_box}` | vendor/kernel/schema exports | provider |
| lib | `exact_schema::bars::TIME_FORMATS as FORMATS` | vendor/kernel/schema exports | provider |
| lib | `control::{Choice, Progress, Range}` | alias of defining row | provider |
| lib | `error::{DecodeError, StyleDomainError, StyleValueError}` | alias of defining row | provider |
| lib | `generated::*` | alias of defining row | provider |
| lib | `props::{PropList, PropValue}` | alias of defining row | provider |
| lib | `shape::ShapeOutside` | alias of defining row | provider |
| lib | `style::{link_segments, uses_env, BoxShadow, Color, ColorValue, Dimension, Edge, Env, EnvRefusal, GridFitContent, GridLine, GridPlacement, GridRepeat, GridRepeatCount, GridTrack, GridTrackComponent, GridTrackMax, GridTrackMin, GridTracks, LineHeight, Rect, Region, RowValue, SegmentVar, StyleValue, TitleBarVar, Transitions, Vec2, ViewportUnit}` | alias of defining row | provider |
| lib | `grouped`, `time`, `clip`, `control`, `corner`, `decorations`, `error`, `generated`, `gradient`, `mono_text`, `position_try`, `props`, `ratio`, `row_json`, `shape`, `style`, `style_tree`, `svg`, `timeline`, `wire` | module prefixes as below | defining group |
| lib | `diagnostic` | `ks_lib_diagnostic` | host boundary |

## Storage overlay

K owns the ordered fallback grammar, block tactics, aspect ratios,
viewport names and basis selection, viewport and pixel tokens, refusal,
lengths and canonical CSS. See the group notes below for other style rows. The caller lends output capacity and holds the
published immutable prefix. Scoped scratch dies with the call.

| Entry | Transport and refusal |
|---|---|
| ks_block_tactic_from_sides, ks_block_tactic_sides | One u32 with top in the low byte. All ones rejects invalid permutations. The Rust const accessor exposes the bytes already returned by K. |
| ks_position_try_fallbacks_parse | One byte per attempt. Read pairs of bits starting at the low end. Zero terminates, 1 is block, 2 inline, 3 start. Empty means none. |
| ks_position_try_fallbacks_css, ks_position_try_fallbacks_debug, ks_aspect_ratio_css | Return the UTF-8 byte count. Like the attempt parser, -1 means invalid, -2 minus the required size requests a retry. Discard the whole scratch prefix on failure. |
| ks_aspect_ratio_parse, ks_aspect_ratio_preferred | Flags 1 for auto and 2 for a pair. No flags rejects syntax. Components are binary32 bits. A zero preferred result means absent. |
| ks_viewport_parse, ks_viewport_unit_all, ks_viewport_unit_name | Wire ordinal minus 14. Invalid unit is all ones, name is little-endian ASCII padded with zeros. Rust keeps the declared enum, constant list and static string references. |
| ks_viewport_unit_basis, ks_style_parse_pixel_length | Receive and return raw binary32 words. The pixel parser uses all ones for invalid input. |
| ks_lib_diagnostic | KsRequest selects lock, chunk source, byte range, newline, completion and release. Rust supplies the caller’s formatting callbacks, lock and writes. |

Coverage aggregates the individual group ledgers. Storage, calc and
environment count newlines on 22 paths, accounting for the difference
between the 25,674 ledger lines and 25,696 listed in the brief.
For a partial file the count is its full Rust size. Only
the behavior in its notes is claimed. No full-file credit follows
from passing a suite while another body remains in Rust.

The root harness has 2,894 Rust lines and the adapters have 1,327. The benchmark
has 37 more. The linked API comparison adds another 200 Rust lines
in [the shared client](shared/oracle/client.rs), 303 in
[the theme and graph comparison](shared/oracle/scope.rs) and 182
in [the retained row comparison](shared/oracle/retained.rs). The extra CLI
comparisons use 151 Rust lines for batches and 59 for text offers
with a 27-line Python runner. The combined import check uses 53
Python lines and the existing K tests. Each group's README
counts its local adapters and test code. All scaffolding is excluded
from coverage. See
[evidence](evidence.json) and [research](research.md).

## Group builds

[Assignments](GROUPS.tsv) use the dependency order in [PLAN.md](PLAN.md).
The root check runs each available group check in an isolated copy, then
builds the combined production sources. A group's SOURCES.txt lists its
ordered paths. The default is the sorted set of its top-level K files.
Only the build-only command skips Rust checks. Both native and Wasm probes pass every shared layout through another
module. The complete artifact shares private helpers in one source. See the
[lead notes](LEAD-NOTES.md) for current decisions.

The check requires version 2 of the compiler's JSON test report.
The [reader](oracle/test_report.py) verifies that every requested file
completed, in order, with at least one test. A negative control must
contain a failed test. An entry error, a missing file or an invalidated
test cannot serve as evidence that a mutation was detected.

## Build adapter

The generator example uses the stock build modules as its oracle.
`ks_write_validate_domain` takes packed schema rows. Each row starts
with two little-endian u32 lengths, then flags, then the field and
codec UTF-8 bytes. Flags in bit order are rare, inherited, cold,
separate, admits_auto, refuses_percent and ends. Success returns a
byte length, -1 indicates malformed input, and -2 minus the length
requests more capacity. A diagnostic carries bit 32 and its own
length. The generator example supplies typed data for unit comparisons.
The integrated build reads the schema through the host protocol. The generated runtime is partly ported as described below.

`ks_codec_emit` selects a Rust storage type, read or write expression,
copy flag, optional grid dispatch or storage path. The adapter transports
the Codec ordinal and borrowed dynamic type name. `ks_emit_row_code`
emits a patch writer, rare or cold copy block or inherited color visitor.
The schema provider supplies the codec names, variants, paths and errors.
The generated Rust code is scaffolding for the runtime overlay.

`ks_schema_default` handles `Codec::default_expr`, `default_of` and
`role_default` with modes 0, 1 and 2. The adapter supplies JSON values
already decoded by the generator example for isolated comparisons. It borrows strings,
passes numeric words as binary64 and passes pairs of tag and payload for
arrays. K checks integer bounds before conversion, resolves color names
in order and writes the actual Rust expression or refusal message.
debug_data.lsrk contains the pinned non-ASCII escape ranges. The Rust
regeneration tool in oracle/ is included in the harness line total.

`ks_emit_storage` writes the full storage section or its rare, cold
or separate subsections. Each row starts with four u32 lengths for the
field, codec, default text and numeric words. The flags and JSON tag
precede those three strings. Numeric words and color names travel in
separate slices. Bit 33 requests scratch capacity. K checks storage
overlap, selects fields, evaluates defaults and orders declarations.
The constant templates in build_templates.lsrk supply Rust syntax.

`ks_generate` takes the same typed columns and one keywords column.
Each keyword has a u32 little-endian byte count or all ones for None.
The grouping buffer holds source offsets and conversion bytes until the
last arm of set_dynamic is emitted. K groups by byte equality, preserves
first occurrence and sends grid rows through their own dispatch.

`ks_generated_safe_area_bits` trims plan text and calls the schema
provider's sc_ignore. All ones indicates a refusal. The Rust adapter
converts the result to Option<u8>. Typed payloads still live in Rust.
The K selection and mask operations are described below.

`ks_decode_error_from_style_domain_error` converts a KsError in domain
1 into domain 2. The domain and payload conventions are in LEAD-NOTES.md.
`ks_error_format` writes compact Debug or Display bytes for a borrowed
error and the static message owned by its caller. The adapter transports
typed Rust variants and their payloads.
A K copy consists of the fixed record and the same borrowed static
message. Cloning the Rust carrier copies only those payloads. There is
no owned buffer to acquire or release. The Error markers have no source
or custom methods. ViewId is a u32. Names and format data in error_names
are in the declaration or wire order of the pinned types.

## Schema input and file requests

The integrated build entry supplies the original JSON bytes to
`ks_build_schema`. K calls the vendored schema compiler, validates the
input tables and packs style, keyword, number and color columns for
`ks_generate`. `ks_build_space` specifies the host buffers. Temporary
offsets live only during a build. The provider limits its retained tree to
64 levels. For open structs, build_skip.lsrk uses the unmodified
base 007 iterative skipper to discard unknown values before retry.
The pull reader in build_value.lsrk checks the retained scale and
default values against the document depth budget before compacting
containers whose contents the generator ignores. Malformed input produces a
refusal. The adapter reports a generic parse error and does not
reconstruct serde's detailed line and column.

`ks_build_action` controls build requests. Completion 0 advances
the build, 1 reports an error and 2 cancels. The adapter performs
the requested operation and returns its result. Requests 1 through
5 register an input, read, generate, obtain the output directory
and publish. Terminal requests 6 through 8 indicate success,
failure and cancellation. The numeric key selects a path or failure
label from `ks_build_path`. oracle/build_io.rs runs the unchanged
Rust entry point with instrumented I/O for order and failure traces.

## Mutation sweeps

For a changed public module run the following from this directory in
the lane environment with `out` set to a scratch directory. Substitute
its selector for paint. The first stage uses the committed Rust answers
and exits on a native failure. Only surviving changes run the Wasm arm.

```sh
init='source "$LANE_ROOT/lane-env.sh" &&'
client='python3 -B shared/oracle/check_module.py paint'
kmutate shared/linked/paint.lsrk --root . --max 40 --jobs 2 --timeout 180 \
    --fast "$init KS_SWEEP_FAST=1 $client" --run "$init $client" --out "$out/sweep.tsv"
```

The default check verifies the [recorded sweeps](shared/oracle/sweeps/)
against the compiler, vendor tree, module source, linked declarations,
scripts, vectors and generated client. The [historical counts](oracle/sweeps.tsv)
distinguish timeouts from refusals. [Equivalent changes](mutation-survivors.tsv)
include their reasons.

The root and group checks rebuild their focused positive controls every
time. For the deterministic faults, [the refusal archive](oracle/refusals.json)
names the clean run and hashes each set of complete controls and mutants,
including the implementation and all K test code. The check also compares
the tests and vectors on disk, verification code, compiler pin, executable,
three test arms and every vendored file. A difference runs the affected
negative tests again. The evidence records reused sets under verified_from
and lists only freshly executed commands. Set `KS_FORCE_FAULTS=1` for a full
rerun. All positive vectors still run together in the complete module.

## Patch and copy operations

All masks contain four little-endian u64 words in StyleId order.
`ks_style_props_apply_patch`, `ks_style_props_clear` and
`ks_style_props_clear_authored` prepare four masks for a commit.
Copy from defaults for the first mask and the patch for the second.
The third and fourth are the new presence and writer masks.
`ks_style_props_cleared_mask` compares the requested clear with
both current masks and returns only changed rows.

`ks_style_props_copy_rows` emits row IDs in the schema writer's order
and computes the resulting mask. It skips a rare or cold block when
both sides are still initial. Overlapping groups or malformed mask
widths return -1. Insufficient capacity returns -2 minus the number
of IDs and leaves the published mask intact. Discard the partial
ID buffer in that case.

For integration the build script saves a second copy of the generated
source with six method bodies replaced. The adapter executes the
returned ID list with typed projections from the K generator.
The [relative row provider](EXPORTS.md#relative-rows-and-stylepropsset_resolved)
selects the slot list for a masked copy. Its resolved-value action
updates the typed projection while leaving authored units intact.
Rust transports those units and their comparison references and
retains the typed payloads and Arc storage. The test compares the first generated
file byte for byte with the original and compiles the second.

`ks_style_props_changed_mask` compares membership and authorship
and returns requests for relative-value comparisons. The second phase
`ks_style_props_changed_relative` marks differences and selects the
remaining typed payload comparisons. A matching relative length suppresses
that last comparison even if it resolved to a different number of pixels.
`ks_style_props_changed_values` merges the requested results. The
adapter projects units to KsRelativeEntry and supplies equality for
two interned expressions or two typed row values. K compares tags,
arguments and factors. Relative storage uses the unit order in
types.lsrk. The parsing and wire functions in lengths use their
separate tag order in lengths/NOTES.md.

## Shared row blocks

For a group of fixed-width scalar rows allocate one u32 owner ID
per live snapshot, one u32 count per backing slot and a flat word table
with one row per slot. Initialize the IDs to 0xffffffff and counts to
zero. Keep the same defaults and column count for the table's lifetime.
`ks_rows_bind` shares a source owner's block or releases the destination
when the source is 0xffffffff. `ks_rows_set` initializes an absent block,
writes in place for a single holder or copies to a free slot before
publishing a change. Only the owner API may modify the IDs or counts.
A table is exclusive to its caller. A payload reference must remain live
while any slot contains it. This layer manages the blocks themselves.

The update status is 0 on success, 1 for a full table or count, 2 for
invalid arguments and 3 for a stale slot. `ks_rows_at` returns the status
in the high word and a value in the low word. An absent owner sees the
initial value. This separate K table is checked against Rust Arc behavior
at rung 2. Typed Rust references in unported rows still use Arc.

The replay carries binary32 storage words verbatim, including signed
zero and a specified NaN payload. These are copies with no floating-point
arithmetic. The [typed comparison](EXPORTS.md#typed-row-equality) tests the 20
inherited child fields against Rust. It compares floating-point fields
with numeric equality, including signed zeros and NaNs. The root
overlay uses [typed child loans](oracle/adapter/typed_child.rs) for
these comparisons. The group adapter in isolation still supplies
its own comparison bits. Both retain the Rust objects. Other patch
variants without a loan implementation still use Rust equality.

Debug escaping uses the pinned Rust
toolchain. Each full check regenerates the Unicode ranges and compares
the complete table against debug_data.lsrk.

## Error formatting and equality

`ks_error_equal` compares canonical KsError records and message bytes.
Zero unused fields on admission. `ks_error_debug` writes either the
complete compact or indented string, or a stream for a Rust Formatter.
In the latter mode bytes 1 through 3 request Debug formatting of
needed, available and row. K emits all other bytes, including variant
names, escaped message text, field labels and punctuation. The numeric
callbacks preserve the caller's lower and upper hexadecimal flags.
Bit 32 plus a length requests scratch capacity. Output shortfall uses
-2 minus the length. Invalid tags or invalid UTF-8 return -1.

## Pre-audit checks

[Aggregate coverage](aggregate.csv) combines the twelve
[storage paths](coverage.csv) at the root with the ledgers from
the fifteen other groups. Each path appears in one coverage.csv.
The storage directory keeps a header for compatibility with the
group runner. Run `python3 -B oracle/style_ledger.py` after a merge
to update the aggregate and waiting counts. The pixel helper lives
with storage and its coverage entry belongs to rows.

The generated-input example compares the stock Rust parsers with
the optimized K library for a million inputs per entry. The pixel
and viewport functions are private, so the example uses the original
definitions in its own modules. The schema stress example uses
Deserialize on the reference side alone. The candidate gets raw bytes.
Generated cases supplement the three-arm and Wasm vectors.

The test build instruments the generated Rust bindings. In a new
process per call site it returns an empty value at that entry, or
a terminal request for the host protocols. It records which entries
the example reached. A successful process with unchanged output
fails the audit unless another example distinguishes the same fault.
The check requires every forwarded entry to be distinguished.
The benchmark uses the original bindings.

The [environment](environment/README.md), [shapes](shapes/README.md)
and [timelines](timelines/README.md) groups document the active subset of each inventory entry. Their local
checks also invoke both stock and integrated Cargo suites. The shapes
oracle redirects only the math calls in the relevant original functions
to the libm reference during harvesting. Its platform comparisons are
in the setup section of the evidence. The unmodified sources are
restored before the stock suites run.


The [timeline interface](timelines/NOTES.md) maps the planned
per-type names above to the current mode argument and word layout.
Six declarations share ks_timeline_parse and ks_timeline_css.
The seventh mode recovers a stored anonymous value. The K range
resolver issues one request per named edge. Rust still publishes
the link cell, owns public strings and invokes the resolver.

For a bounded parallel run set KS_FAULT_JOBS=2. The default runs
one fault at a time. Both paths require the same positive controls,
three-arm refusal of each fault and the same skipped-call checks.

The [color group](colors/README.md) owns the legacy and wide
parsers, component and CSS conversion, profile selection, mark
bits, table commands, counters and sweep plan. The
[entry points](colors/NOTES.md) use the same provider declarations
as shapes. The Rust host still retains its string and slot maps,
locks and thread scopes.

The [roles group](roles/README.md) uses ks_role, ks_role_flags,
ks_role_pair and ks_theme_property for lookup, classification,
appearance pairs and CSS keys. Interning uses ks_native_name_ok,
ks_platform_literal, ks_parse_platform and ks_platform_slot.
Updates use ks_reports, ks_roles_table, ks_roles_override and
ks_roles_generation. See [the contracts](roles/NOTES.md) for
packing and [the ledger](roles/coverage.csv) for scope. The
adapter supplies synchronized backing maps, reference counts,
weak registrations, TLS, wide retention and Rust CSS consumers.

Every build checks the base 007 files against the recorded
snapshot digests. A checkout with the shared base tree also
compares its most recent snapshot byte for byte. The output
lists the matching snapshot for every file.

The [gradient group](gradients/README.md) maps the image and
mask grammar to ks_grad_layers, ks_grad_header, ks_grad_stop,
ks_grad_result and ks_grad_finish. It also provides ks_grad_axis,
ks_grad_geometry, ks_grad_premultiply and the placement sequence
in [the ABI notes](gradients/NOTES.md). Rust still dispatches
theme and wide lookups, interpolates resolved colors and produces
the two text formats.

The [calc group](calc/README.md) maps Node::value to ks_calc_value
and ContainerUnit::parse to ks_calc_unit. Its tree reader and
writer, author limits, unit reduction, owner selection and literal
formatting share the [preorder interface](calc/NOTES.md).
See its [ledger](calc/coverage.csv) for the expression grammar,
generic indexing, token substitution and other Rust responsibilities.

After a successful root check, every lead-owned group that ran
also receives its current evidence. The invocation field identifies
the joint run. The root replay, Rust comparisons, compiler identity
and Wasm proof apply to the same joined library. The group report
names its own refused mutations and preserves the focused command
log under groups. The root evidence holds all siblings and the
storage faults. Invoking a group directly still runs an independent
comparison with its own focused mutation pass.

The [grid group](grid/README.md) maps placement and line writing
to ks_grid_placement and ks_grid_css. Use ks_grid_words for flow,
item alignment and the none keyword. The track path uses
ks_grid_token, ks_grid_template and ks_grid_allowed as described
in [the call contracts](grid/NOTES.md). The [ledger](grid/coverage.csv)
separates the grammar from Rust tokenization, calculation requests,
typed storage and row dispatch.

The [SVG group](svg/README.md) shares path parsing and segment
storage with shapes. ks_svg_read, ks_svg_motion and ks_svg_points
select the three output formats. The [contracts](svg/NOTES.md)
describe transforms, normalized attribute lengths, color requests,
paint ordering, dash patterns, filter lists and geometry.
See the [ledger](svg/coverage.csv) for typed environment, color
and node operations that still run in Rust.

The [effects group](effects/README.md) supplies the grammar and
renderer for backdrop filters, color requests for strokes,
palettes and shadows, transform parsing, typed scalar row
selection, border widths and shading. See [the ABI](effects/NOTES.md)
for the request sequence and [the ledger](effects/coverage.csv)
for the linked grammars and value owners that remain in Rust.

### Regression coverage

After the ordinary style and dependent suites, the runner asks
Cargo for the grammar_and_recursion test binary. It runs each
original case in isolation with the integrated binding tracer.
A second invocation skips a specific binding and must fail that
test. The trace for repeated URLs must include the clip reader
as well as the paint reader. See rung3.regressions for the calls
and the denied binding in each case. This adds a Python driver
and no handwritten Rust. Counts for the two suites exclude
all these repeated runs.

The [properties and text group](properties_text/README.md)
covers ordered key and handle mutation, control policy, UTF-16
reconciliation, monospace line measurement and shared schema
grammars. [The ABI](properties_text/NOTES.md) describes
ownership of opaque payloads, packing and rejection. The
[ledger](properties_text/coverage.csv) separates these decisions
from borrowed typed storage, inheritance and publication.

The [lengths group](lengths/README.md) covers metrics, relative
units, scales, theme lookups and typeface parsing. Its
[interface](lengths/NOTES.md) explains callback order and wire
progress on refusal. See [the ledger](lengths/coverage.csv) for
the Rust owners of typed payloads, thread state and callbacks.

The [wire group](wire/README.md) owns flags, tagged scalar
encodings, structural validation of motion streams and row
JSON formatting. Its [ABI](wire/NOTES.md) describes the
committed cursor, shortfall, suffix requests and retry on
short output. The [file table](wire/coverage.csv) identifies
the borrowed and allocated Rust payloads still in use.

The [rows group](rows/README.md) supplies box shorthand
scanning and expansion, scalar conversion and projection,
CSS output and ordered mask checks. The [calling convention](rows/NOTES.md)
explains the u64 cursor and host requests. The [file table](rows/coverage.csv)
lists the typed value, font and comparison handling still in Rust.

The [tree group](tree/README.md) stores the graph in K, including
the node index, parent and ordered child links, roots and DFS state.
The [calling convention](tree/NOTES.md) covers growth and retries,
batched edits and cascade queries. The [file table](tree/coverage.csv)
lists the Rust ownership that remains.

The [shared consumer check](shared/oracle/consumers.py) is a
161-line supplemental driver for an integrated checkout. Run
`python3 -B shared/oracle/consumers.py` to test the two
[callbacks](EXPORTS.md#callbacks-requested-by-other-crates) with
the requesting crates' own fixtures. The script assembles the CLI
text function and its dependencies in temporary storage. It checks
both native and Wasm results and rejects altered K providers.
It does not update consumer sources or their coverage.
