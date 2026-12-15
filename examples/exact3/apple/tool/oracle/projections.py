"""Exact reachable declarations for the plan-site and control consumers."""

import re

def selected(source, names):
    # Extract intact declarations, including the complete indented body.
    blocks = dict((m[1], m[0]) for m in re.finditer(
        r"^(?:pub )?(?:record|const|fn) (\w+)\b[^\n]*(?:\n+\t[^\n]*)*", source, re.M))
    return "\n\n".join(blocks[k] for k in names.split()) + "\n"

def declarations(path, source):
    name = path.as_posix()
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
        return selected(source,"EO_FLAT EO_NOTEBOOK eo_select eo_with")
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
