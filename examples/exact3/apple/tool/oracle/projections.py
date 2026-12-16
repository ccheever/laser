"""Exact reachable declarations for the plan-site and control consumers."""

import re

def selected(source, names):
    # Extract intact declarations, including the complete indented body.
    blocks = dict((m[1], m[0]) for m in re.finditer(
        r"^(?:pub )?(?:record|const|fn) (\w+)\b[^\n]*(?:\n+\t[^\n]*)*", source, re.M))
    return "\n\n".join(blocks[k] for k in names.split()) + "\n"

# Reachable plan decoder declarations, kept in provider order.
CODEC = {
    "account/classify.lsrk": "PLAN_ACCOUNT_FAILED PLAN_ACCOUNT_OP_SEND plan_account_span plan_account_same plan_account_lower plan_account_named plan_account_contains plan_account_unit plan_account_resource plan_account_any_string plan_account_send plan_account_sends plan_account_call plan_account_credentials plan_account_credentialed plan_needs_account_classification",
    "writer.lsrk": "plan_writer_rollback plan_writer_fits plan_writer_bytes_within plan_writer_bytes plan_writer_word_within plan_writer_word plan_writer_into_vec",
    "debug.lsrk": "plan_strings_escape",
    "pool.lsrk": "plan_strings_new plan_text_byte plan_strings_decode plan_strings_escape_code plan_strings_quote plan_strings_undo",
    "schema/codec.lsrk": "plan_schema_width",
    "semantics/paths.lsrk": "plan_semantics_segment plan_is_portable_asset_path",
    "semantics/sources.lsrk": "PLAN_STATIC_PAGES PLAN_HAPTIC_KINDS PLAN_ACTIVITY_PLACEMENTS plan_account_field",
    "semantics/components.lsrk": "plan_semantics_bad plan_semantics_ok plan_semantics_full plan_def_frame PlanSemanticsRegion PlanSemanticsVertex PlanSemanticsEdge plan_semantics_enclosing plan_semantics_dag plan_semantics_frames plan_validate_components",
    "semantics/topology.lsrk": "plan_semantics_issue plan_semantics_site_error plan_semantics_depth PlanSemanticsTypeStep plan_semantics_acyclic plan_list_maximum plan_persistable plan_validate_mutation_slot plan_semantics_maxima plan_semantics_timer plan_semantics_regions",
    "code/check_code.lsrk": "PlanCodeJump plan_code_boundary plan_code_bad_jump plan_check_code",
    "code/asm.lsrk": "plan_asm_new plan_code_arg plan_code_empty plan_asm_op plan_asm_simple plan_code_one plan_asm_list plan_asm_str plan_asm_load_item plan_asm_field plan_asm_call",
    "code/page.lsrk": "plan_code_page_call plan_code_key_seen plan_code_key_field plan_bytecode_page_query_key",
    "values/slots.lsrk": "PlanValuesSlot",
    "values/scalar.lsrk": "PLAN_VALUE_NONE plan_values_bad plan_value_tag plan_value_unit plan_value_none plan_value_number plan_value_bool plan_value_is_str plan_values_inline plan_values_byte plan_values_len",
    "values/shared.lsrk": "plan_values_blank plan_values_handle plan_values_shared plan_values_live plan_values_alloc plan_value_retain plan_values_drop plan_value_release plan_items_as_slice plan_items_from",
    "values/text.lsrk": "plan_values_text_block plan_value_text_len plan_value_text plan_str_cmp plan_str_eq plan_values_mix plan_str_hash plan_value_str_identity",
    "values/value.lsrk": "PlanValuesBudget PlanValuesFrame plan_values_budget plan_values_unlimited plan_values_finite plan_values_shallow_hash plan_values_object_hash plan_values_shallow_eq plan_values_intern plan_values_cache plan_values_leaf plan_values_discard plan_values_pop plan_values_emit plan_values_top plan_values_ready plan_values_step plan_values_read plan_value_from_bytes_bounded plan_value_from_bytes",
    "texts/hour.lsrk": "plan_texts_lower",
    "texts/common.lsrk": "plan_texts_span plan_texts_empty plan_texts_put plan_texts_cmp plan_texts_is plan_texts_space plan_texts_skip plan_texts_trim plan_texts_diagnostic",
    "texts/strings.lsrk": "PlanTextsPiece plan_texts_bad plan_texts_error plan_texts_expression plan_texts_piece plan_texts_validate_bounded plan_validate_message",
    "texts/locales.lsrk": "PlanTextsLocale PlanTextsEntry PlanTextsSlot plan_texts_equal_ci plan_texts_table plan_texts_reference plan_texts_check_table plan_texts_check_rows plan_validate_texts",
    "semantics/base.lsrk": "plan_semantics_list plan_semantics_activity plan_semantics_routes plan_semantics_resources plan_semantics_surfaces plan_semantics_fonts plan_semantics_text_slot plan_semantics_looks",
    "semantics/validate.lsrk": "plan_semantics_query_buffer plan_semantics_query plan_semantics_pages plan_validate_semantics",
    "semantics/diagnostics.lsrk": "PLAN_SEMANTICS_ERRORS PLAN_SEMANTICS_CODE_ERRORS plan_semantics_number plan_semantics_quote plan_semantics_template plan_semantics_display",
    "codec/layout.lsrk": "PLAN_TABLE_COUNT PLAN_CODEC_LAYOUT",
    "codec/tables.lsrk": "PLAN_MAX_TABLE_ROWS PLAN_HEADER_EXT_FEATURES PLAN_HEADER_COMPILER_IDENTITY plan_mask_has plan_mask_add plan_mask_equal plan_codec_name plan_codec_table_digest plan_codec_fields plan_codec_some",
    "codec/header.lsrk": "PLAN_CODEC_TERMINAL PLAN_CODEC_SNAPSHOT PLAN_CODEC_DIRECTORY plan_codec_bad plan_codec_unadmitted plan_codec_extensions plan_codec_text plan_codec_id plan_codec_empty_header plan_codec_header PLAN_CODEC_GUI",
    "codec/read.lsrk": "PlanCodecView plan_codec_pool plan_codec_directory plan_codec_scan plan_codec_cell plan_codec_rows plan_codec_read plan_codec_view",
    "codec/validate.lsrk": "plan_codec_scratch plan_codec_project plan_codec_references plan_validate_admitted plan_validate_admitted_options plan_validate plan_decode_admitted",
    "vendor/base/table.lsrk": "base_key_equal base_probe base_map64 base_map_bytes",
    "envelopes/fields.lsrk": "PLAN_ENV_SITE_WIDTH PLAN_ENV_OPERATIONS PLAN_ENV_SITES_TABLE PLAN_ENV_ORDER_TABLE plan_env_unknown plan_env_take plan_env_read_account plan_env_read_order plan_env_read_site plan_env_count_rows plan_env_read_texts plan_env_read_served plan_env_read_declaration",
    "codec/owned.lsrk": "plan_codec_copy_text plan_codec_loan",
    "collection/admission.lsrk": "plan_collection_opened plan_collection_room plan_collection_load_body plan_collection_plan_decode_with",
    "collection/arguments.lsrk": "plan_collection_target plan_collection_read_unit plan_collection_built_record plan_collection_draft plan_collection_scan_arguments plan_collection_drafts plan_collection_arguments",
    "collection/body.lsrk": "PLAN_COLLECTION_EACH PLAN_COLLECTION_ORDINARY_EACH PLAN_COLLECTION_LIST plan_collection_body_extensions plan_collection_body_skip plan_collection_body_header plan_collection_body_read plan_collection_body_key plan_collection_body_root plan_collection_body_space plan_collection_body_named plan_collection_body_status plan_collection_body_shape plan_collection_body_check",
    "collection/declaration.lsrk": "PLAN_COLLECTION_DIGEST PLAN_COLLECTION_PROJECTED_DIGEST PLAN_COLLECTION_SERVED_DIGEST PLAN_COLLECTION_EXTENDED_DIGEST PLAN_COLLECTION_ORIGIN PLAN_COLLECTION_SERVED PLAN_COLLECTION_ASCENDING PLAN_COLLECTION_REPLY PLAN_COLLECTION_NO_ORDER PLAN_REFUSE_COUNT PLAN_REFUSE_NAME PLAN_REFUSE_AUTHORITY PLAN_REFUSE_ORDER PLAN_REFUSE_PITCH PLAN_REFUSE_SHAPE PLAN_REFUSE_KEY PLAN_REFUSE_REGION PLAN_REFUSE_ACTION PLAN_REFUSE_STATEMENT PLAN_REFUSE_ARGUMENT PLAN_REFUSE_RESULT PLAN_REFUSE_STATUS PLAN_REFUSE_BODY_GUARD PLAN_REFUSE_TOO_LARGE PLAN_REFUSE_NO_PORT PLAN_REFUSE_REPLACE_WHOLE PLAN_REFUSE_SET_FIELDS PLAN_REFUSE_ACCOUNT_POLICY PLAN_REFUSE_ACCOUNT_SOURCE PLAN_REFUSE_ACCOUNT_PROJECTION PLAN_REFUSE_ACCOUNT_FETCH PLAN_REFUSE_DECLARATION PLAN_REFUSE_SOURCE plan_collection_empty_text plan_collection_empty plan_collection_result plan_collection_format plan_collection_status plan_declaration_default_order plan_declaration_is_in_served_order plan_declaration_has_projected_order plan_declaration_projected_order plan_declaration_has_mapped_fields plan_declaration_has_composite_key plan_collection_extended plan_collection_validate_declaration",
    "collection/decoded.lsrk": "plan_collection_text plan_collection_composite_key plan_collection_load plan_collection_code_eq plan_collection_region plan_collection_statements plan_collection_bool plan_collection_outcome plan_collection_served plan_collection_check_status plan_collection_check_decoded plan_collection_notebook_write_stamps",
    "collection/diagnostics.lsrk": "plan_collection_nested plan_collection_fix plan_collection_render plan_collection_error_display",
    "collection/frame.lsrk": "plan_collection_read_block plan_collection_read_frame plan_collection_frame",
    "collection/pointers.lsrk": "plan_collection_served_graphql_pointer plan_collection_tokens plan_collection_parse_field_pointer plan_collection_row_field plan_collection_path_cmp plan_collection_path_conflict plan_collection_invalid_field_pointer",
    "collection/readers.lsrk": "plan_collection_plan_decode",
    "collection/write_sites.lsrk": "plan_write_sites_from plan_write_sites_len plan_write_sites_is_empty plan_write_sites_access",
}

VECTORS = {
    "vector/arc.lsrk": "SVG_SCALED_ARC_LIMIT svg_angle svg_tangent svg_arc",
    "vector/geometry.lsrk": "vector_estimate_path_length",
    "vector/lower.lsrk": "vector_space vector_range vector_axis vector_aspect vector_number vector_length vector_sep vector_lengths vector_numeric_length",
    "vector/plan.lsrk": "vector_constant vector_plan_index vector_dynamic_row vector_sort vector_pass vector_merge vector_publish_order",
    "vector/record.lsrk": "vector_RUNTIME_MAX_COMPUTED_DASHES vector_RUNTIME_MIN_DASH_PERIOD vector_finite vector_check_dash_budget vector_hypot vector_shape_length",
    "vector/shapes.lsrk": "vector_coordinate vector_lower_shape vector_transform",
    "vector/svg_math.lsrk": "svg_acos",
    "vector/template.lsrk": "vector_path_words vector_path_data",
    "vector/utf8.lsrk": "vector_utf8",
    "vector/vendor/libm/cube.lsrk": "base_m_abs",
    "vector/vendor/libm/power.lsrk": "base_m_invalid base_m_hi base_m_ldexp",
    "vector/vendor/libm/roots.lsrk": "base_m_square_tail base_hypot base_hypotf",
    "vector/vendor/libm/trig.lsrk": "BaseMathReduced BaseMathAnglePart BaseMathTriple BASE_M_TWO_OVER_PI base_m_chunk base_m_distill base_m_leading base_m_angle_term base_m_compress base_m_large_angle base_m_reduce base_m_sincos base_m_asin_ratio base_m_arc base_m_tan_kernel base_m_tan",
    "vector/vendor/svg/affine.lsrk": "SVG_ZERO SVG_ONE svg_identity svg_no_matrix svg_apply svg_mul svg_translate svg_scale svg_invalid svg_number svg_sep svg_word",
    "vector/vendor/svg/color_types.lsrk": "ColorFields ColorValue ColorParsed",
    "vector/vendor/svg/common.lsrk": "COLOR_SRGB COLOR_LINEAR COLOR_P3 COLOR_P3_LINEAR COLOR_A98 COLOR_PROPHOTO COLOR_REC2020 COLOR_XYZ50 COLOR_XYZ65 COLOR_LAB COLOR_LCH COLOR_OKLAB COLOR_OKLCH COLOR_PQ COLOR_HLG COLOR_HDR_LINEAR COLOR_HSL COLOR_HWB color_signed_value color_smaller color_larger color_clamp color_rem color_wrap color_hsl_channel color_hsl_rgb color_hwb_rgb color_byte color_pack",
    "vector/vendor/svg/named.lsrk": "color_lower color_spells color_named",
    "vector/vendor/svg/path.lsrk": "svg_skip_sep svg_sign svg_run svg_lex svg_parse_points svg_arity svg_absolute svg_draw svg_parse_d",
    "vector/vendor/svg/predicates.lsrk": "svg_is",
    "vector/vendor/svg/segments.lsrk": "svg_simple svg_store svg_within svg_reflect svg_raise svg_quad svg_polyline",
    "vector/vendor/svg/syntax.lsrk": "color_digit color_keyword color_scans COLOR_NUMBER COLOR_PERCENT COLOR_DEG COLOR_GRAD COLOR_RAD COLOR_TURN COLOR_MISSING COLOR_PROFILE COLOR_INVALID color_invalid_fields color_keyword_space color_function_space color_space_byte color_skip color_stop color_span color_token color_fields color_scaled color_rgb_value color_value color_end_trim",
    "vector/vendor/svg/text.lsrk": "SVG_BAD svg_equal",
    "vector/vendor/svg/transform.lsrk": "SVG_MAX SVG_FULL svg_transform svg_argument svg_function svg_missing_open svg_parse_transforms svg_get_transform svg_function_matrix svg_matrix svg_is_finite",
    "vector/vendor/svg/trig.lsrk": "SVG_PI SVG_RADIANS svg_rotate",
    "vector/vendor/svg/types.lsrk": "SvgAffine SvgPoint SvgNumber SvgEllipse SvgTangent SvgPaint SvgCursor SvgPath SvgSeg SvgTransform SvgBox",
    "svg-parse/color.lsrk": "svg_parse_hex svg_kind svg_fixed svg_css_color svg_trimmed_css svg_top_level_comma svg_value svg_parse_color_value svg_non_url svg_quote svg_parse_paint",
    "svg-parse/generated.lsrk": "SVG_NODE_Svg SVG_NODE_SvgGroup SVG_NODE_SvgPath SVG_NODE_SvgPolyline SVG_NODE_SvgPolygon SVG_NODE_SvgCircle SVG_NODE_SvgLine SVG_NODE_SvgRect SVG_NODE_SvgEllipse SVG_PROP_AccessibilityLabel SVG_PROP_TestId SVG_PROP_AccessibilityElementsHidden SVG_PROP_ViewBox SVG_PROP_PreserveAspectRatio SVG_PROP_Points SVG_PROP_D SVG_PROP_X1 SVG_PROP_Y1 SVG_PROP_X2 SVG_PROP_Y2 SVG_STYLE_Width SVG_STYLE_Height SVG_STYLE_OverflowX SVG_STYLE_OverflowY SVG_STYLE_Opacity SVG_STYLE_TextColor SVG_STYLE_Fill SVG_STYLE_Stroke SVG_STYLE_StrokeWidth SVG_STYLE_StrokeLinecap SVG_STYLE_StrokeLinejoin SVG_STYLE_StrokeMiterlimit SVG_STYLE_StrokeDasharray SVG_STYLE_StrokeDashoffset SVG_STYLE_FillOpacity SVG_STYLE_StrokeOpacity SVG_STYLE_FillRule SVG_STYLE_Cx SVG_STYLE_Cy SVG_STYLE_R SVG_STYLE_X SVG_STYLE_Y SVG_STYLE_Rx SVG_STYLE_Ry SVG_STYLE_Transform SVG_STYLES SVG_ROLES",
    "svg-parse/ids.lsrk": "svg_role",
    "svg-parse/view_box.lsrk": "svg_contains svg_tied_scale svg_view_box_transform",
    "svg-parse/vendor/color/parse.lsrk": "color_empty color_fraction color_unpack color_amount color_finish color_parse",
    "svg-parse/vendor/color/platform.lsrk": "COLOR_RIGHT_TIE",
    "vector/vendor/base/number.lsrk": "base_float",
}


def declarations(path, source):
    name = path.as_posix()
    if name.endswith("/vendor/web-bake/errors.lsrk"):
        return selected(source, "wb_decimal")
    if name.endswith("/haptics/vendor/plan/sources.lsrk"):
        # The other five source predicates come from core_plan's selected module.
        return selected(source, CODEC["semantics/sources.lsrk"])
    if name.endswith(("/world/vendor/base/json.lsrk", "/world/vendor/base/number.lsrk")):
        return source
    for suffix, definitions in VECTORS.items():
        if name.endswith("vendor/"+suffix):
            return selected(source, definitions)
    if "vendor/plan/" in name and name.split("vendor/plan/")[-1] in CODEC:
        return selected(source, CODEC[name.split("vendor/plan/")[-1]])
    if name.endswith("vendor/kernel/style/words.lsrk"):
        return selected(source, "ks_word")
    if name.endswith("vendor/kernel/style/style_viewport.lsrk"):
        return selected(source, "ks_pixel_number ks_style_parse_pixel_length")
    if name.endswith("vendor/kernel/style/svg/length.lsrk"):
        return selected(source, "ks_svg_word")
    if name.endswith("vendor/kernel/style/svg/paint.lsrk"):
        return selected(source, "ks_svg_quote ks_svg_fragment")
    if name.endswith("vendor/kernel/style/vendor/num/lib.lsrk"):
        return selected(source, "num_css num_css_f64")
    if name.endswith("vendor/kernel/style/vendor/svg-parse/types.lsrk"):
        return selected(source, "SvgSpan")
    if name.endswith("vendor/kernel/style/vendor/svg-parse/text.lsrk"):
        return selected(source, "svg_space svg_ws svg_trim svg_find")
    if name.endswith("vendor/kernel/style/vendor/svg-parse/affine.lsrk"):
        return selected(source, "svg_valid")
    if name.endswith("vendor/engine/origin/links.lsrk"):
        return selected(source,"EO_FLAT EO_NOTEBOOK eo_select eo_with eo_bits")
    if name.endswith("vendor/kernel/style/vendor/num/writer.lsrk"):
        return selected(source, "num_byte num_bytes num_char")
    if name.endswith("vendor/kernel/style/vendor/num/text.lsrk"):
        return selected(source, "num_ascii num_unsigned")
    if name.endswith("vendor/kernel/style/position_try.lsrk"):
        return selected(source, "ks_append")
    if name.endswith("vendor/engine/carrier/vendor/style_api/json.lsrk"):
        return selected(source, "STYLE_BAD")
    if name.endswith("vendor/engine/carrier/drawing.lsrk"):
        return selected(source, "ec_roster")
    if name.endswith("vendor/modules/packages/local-server/address.lsrk"):
        return selected(source, "ls_put")
    if name.endswith("vendor/modules/packages/local-server/query.lsrk"):
        return selected(source, "ls_lossy")
    if name.endswith("vendor/engine/core_link/manifest.lsrk"):
        return selected(source, "cl_json_error")
    if name.endswith("vendor/base/number.lsrk"):
        return selected(source, "base_format_width base_multiply base_shift base_magnitude base_subtract base_halve base_digits base_scale10 base_upper base_shortest base_render base_display base_exact base_decimal_slow base_inverse base_medium base_decimal_fast base_bad_decimal base_special base_read_decimal")
    if name.endswith("vendor/base/json.lsrk"):
        return selected(source, "base_space base_unit base_unquote")
    if name.endswith("vendor/engine/core_plan/native/words.lsrk"):
        return selected(source, "cp_native_eq")
    if name.endswith("vendor/engine/core_plan/native/presentation.lsrk"):
        return selected(source, "CP_NATIVE_ROW cp_presentation_policy_planar_rotation cp_native_timing cp_native_transition cp_native_guarded cp_presentation_style cp_presentation_carries cp_presentation_planar_rotation")
    if name.endswith("vendor/engine/core_plan/native/vendor/native0.lsrk"):
        return selected(source, "ScSpan sc_lower sc_ci sc_space sc_digit sc_skip sc_word sc_finite sc_css_number sc_float sc_suffix sc_angle sc_axis sc_rotation num_format_width num_multiply num_scale10 num_shift num_compare num_subtract num_halve num_exact num_decimal_slow num_inverse num_medium num_decimal_fast num_bad_decimal num_special num_read_decimal num_is_css_number num_parse_f64 num_utf8 ColorTriple color_magnitude color_sign_of color_scale color_exp_polynomial ColorReduced COLOR_TWO_OVER_PI color_chunk ColorAnglePart color_distill color_leading color_angle_term color_compress color_large_angle color_reduce color_sincos MOTION_NONE MotionSpan MotionCurve MotionSpringCurve MotionSpringMath MotionSpringAxis MotionNumber MotionSpringConfig MotionSpringSample MotionTransition motion_finite MOTION_WORD_EASING_KEYWORDS MOTION_PARSE_EASING_FUNCTIONS motion_fold motion_equal_ascii motion_word_is_number motion_no_number motion_word_number motion_word_strip_unit motion_word_time motion_word_time_like motion_word_lookup motion_word_easing_call MOTION_EASING_MAX_LINEAR_STOPS motion_magnitude motion_easing_validate MOTION_LN2_HIGH MOTION_LN2_LOW motion_log_scale motion_math_exp motion_math_expm1 MOTION_SPRING_REST_THRESHOLD MOTION_SPRING_MAX_DURATION MOTION_SPRING_SAMPLE_RATE motion_spring_config_default motion_spring_sample_at_rest motion_osc_validate motion_spring_coefficients motion_osc_result")
    if name.endswith("vendor/engine/core_plan/native/vendor/native1.lsrk"):
        return selected(source, "motion_osc_sample motion_osc_restore motion_spring_axis motion_spring_basis motion_spring_eval motion_spring_curve motion_spring_config_validate motion_spring_end motion_spring_config_settle_time MOTION_PROPERTY_COUNT MOTION_PROPERTY_NAMES motion_property_span motion_property_matches motion_property_from_author_name MOTION_TRANSITION_MAX_TRANSITIONS MOTION_TRANSITION_ALL MOTION_TRANSITION_BORDER MOTION_TRANSITION_SPRING motion_transition_property_covers motion_transition_eq motion_transition_property_from_name motion_transition_validate MOTION_PARSE_POSITIONS MOTION_PARSE_SHORT motion_parse_space motion_parse_trim motion_parse_sep motion_parse_time motion_parse_count motion_parse_stop motion_parse_fill motion_parse_easing motion_parse_selector motion_parse_validate motion_parse_reason motion_parse_parts motion_transitions_parse")
    if name.endswith("vendor/engine/core_plan/native/vendor/num/records.lsrk"):
        return selected(source, "NumDecimal NumWidth")
    if name.endswith("vendor/engine/core_plan/native/tables.lsrk"):
        return selected(source, "CP_NATIVE_NONE cp_presentation_hears_pan cp_presentation_selects")
    if name.endswith("vendor/engine/core_plan/native/nodes.lsrk"):
        return selected(source, "cp_presentation_request cp_presentation_scale_origin cp_presentation_has_gesture cp_native_nodes_valid cp_native_hears cp_native_drag cp_presentation_invalid_handles")
    if name.endswith("vendor/engine/core_link/paint_values.lsrk"):
        return selected(source, "cl_trim cl_active cl_layers cl_blur")
    if name.endswith("vendor/apple/stamp/vendor/plan/kernel-helpers/schema.lsrk"):
        return selected(source, "KH_PropId_Id KH_PropId_Dataset KH_PropId_ReorderFor KH_PropId_HeightDragFor KH_PropId_TransformDragFor KH_StyleId_CornerShape KH_StyleId_RotateAxis KH_StyleId_BackgroundImage KH_StyleId_Filter KH_StyleId_Rotate KH_StyleId_LayoutTransition")
    if name.endswith("vendor/apple/stamp/gesture.lsrk"):
        return selected(source, "ast_dataset ast_presentation")
    if name.endswith("vendor/kernel/schema/rom.lsrk"):
        return selected(source, "SC_ROM")
    if name.endswith("vendor/kernel/schema/build/rows.lsrk"):
        return selected(source, "sc_kind sc_len sc_child sc_is sc_field sc_group sc_row sc_locate sc_bool sc_nat sc_row_id sc_by_id")
    if name.endswith("vendor/kernel/schema/metrics.lsrk"):
        return selected(source, "sc_metric_kind sc_named sc_cell")
    if name.endswith("vendor/kernel/schema/common.lsrk"):
        return "\n".join((source.splitlines()[0], selected(source, "sc_hex"),
            source[source.index("fn sc_eq("):source.index("fn sc_lower(")],
            source[source.index("fn sc_utf8("):source.index("fn sc_skip(")],
            source[source.index("fn sc_flag("):source.index("fn sc_finite(")]))
    if name.endswith("vendor/kernel/schema/control.lsrk"):
        return source[:source.index("@export_abi\nfn test_sc_control")]
    if name.endswith("vendor/engine/core_plan/sites/clock.lsrk"):
        return source.splitlines()[0]
    if name.endswith("vendor/engine/core_plan/sites/facts.lsrk"):
        return selected(source, "CP_SITES_STYLE CP_SITES_TAG CP_SITES_WORDS cp_sites_component cp_sites_word cp_sites_enclosing_row cp_sites_last cp_sites_literal") + source[source.index("fn cp_sites_node("):source.index("fn cp_sites_span(")]
    if name.endswith("vendor/engine/core_plan/sites/sites.lsrk"):
        return source[:source.index("fn cp_sites_native_paragraph(")] + selected(source, "cp_site_section_header")
    if name.endswith("vendor/engine/core_plan/display/selection.lsrk"):
        return selected(source, "cp_display_label cp_selection_binding cp_display_passive cp_uses_text_selection cp_plain_text_style cp_selectable_text cp_selectable_group")
    if name.endswith("vendor/engine/core_plan/display/common.lsrk"):
        return selected(source, "CP_DISPLAY_NONE cp_display_flag cp_display_fits cp_display_append cp_display_text cp_display_equal cp_display_direct")
    if name.endswith("vendor/engine/core_plan/display/diagnostic.lsrk"):
        return "@export_abi\n" + selected(source, "cp_display_dictionary")
    if name.endswith("vendor/engine/core_link/predicates.lsrk"):
        return source[source.index("fn cl_tagged("):source.index("@export_abi\npub fn cl_plan_uses_video(")]
    if name.endswith("vendor/engine/core_link/fonts.lsrk"):
        return source[source.index("@export_abi\npub fn cl_plan_uses_select("):]
    if name.endswith("vendor/scene/walk_stub.lsrk"):
        return (source[source.index("const SCENE_ROLES:"):source.index("// str::trim")] +
                source[source.index("fn scene_equal_word("):source.index("// 0..N are roles")])
    if name.endswith("vendor/apple/stamp/lib.lsrk"):
        return selected(source, "ast_eq")
    if name.endswith("vendor/engine/core_plan/sites/visibility.lsrk"):
        return selected(source, "cp_visibility_declaration cp_hidden_label cp_visibility_carried")
    if name.endswith("vendor/apple/stamp/classify.lsrk"):
        return source[source.index("@export_abi\npub fn ast_heading("):source.index("@export_abi\npub fn ast_row_default(")] + selected(source, "ast_sites ast_descendant ast_row_default ast_carried ast_trim")
    if name.endswith("vendor/engine/core_plan/types.lsrk"):
        return selected(source,
            "CpInstruction CpLiteral CpTier2Promotion")
    if name.endswith("vendor/engine/core_plan/bytecode/vendor/core-eval/strings.lsrk"):
        return selected(source,
            "CE_BAD CE_SPACE")
    if name.endswith("vendor/engine/core_plan/bytecode/vendor/core-eval/wire.lsrk"):
        return selected(source,
            "CE_WIDTH CE_ARITY ce_roster ce_instruction")
    if name.endswith("vendor/engine/core_plan/bytecode/vendor/selected.lsrk"):
        return selected(source,
            "PLAN_RUNNER_OWNED_SOURCES plan_semantics_words plan_is_account_source "
            "plan_runner_owned_source plan_host_owned_source")
    if name.endswith("vendor/engine/core_plan/bytecode/scan.lsrk"):
        return selected(source,
            "CP_BC_NONE cp_bytecode_step cp_bytecode_empty cp_literal")
    if name.endswith("vendor/engine/core_plan/bytecode/flow.lsrk"):
        return selected(source,
            "cp_guard_call")
    if name.endswith("vendor/engine/core_plan/bytecode/tables.lsrk"):
        return selected(source,
            "cp_bytecode_span cp_bytecode_word cp_bytecode_same cp_bytecode_direct "
            "cp_bytecode_read cp_bytecode_terminal cp_bytecode_source cp_bytecode_append "
            "cp_bytecode_room")
    if name.endswith("vendor/engine/core_plan/bytecode/branch.lsrk"):
        return selected(source,
            "cp_bytecode_alternative cp_value_expr cp_bytecode_kind cp_bytecode_value "
            "cp_bytecode_add cp_bytecode_guard cp_bytecode_decision cp_bytecode_branch")
    if name.endswith("vendor/engine/core_plan/bytecode/domains.lsrk"):
        return selected(source,
            "cp_bytecode_display cp_bytecode_host cp_external_slot cp_bytecode_arm "
            "cp_bytecode_optional cp_bytecode_toggle cp_binding_literal_value cp_bytecode_writer "
            "cp_bytecode_slot cp_bytecode_equal_expr cp_binding_values cp_binding_closed_values "
            "cp_active_press_cue cp_has_press_action")
    if name.endswith("vendor/engine/core_plan/bytecode/queries.lsrk"):
        return selected(source,
            "cp_bytecode_command cp_any_command cp_app_source_names cp_bytecode_quiet "
            "cp_never_wakes")
    return source
