from pathlib import Path
import struct
from collections import defaultdict


def evaluator():
    """Use the provider's decoder, lowering, stack, branches and arithmetic."""
    import re
    root = Path(__file__).resolve().parents[2] / "vendor/engine/core-eval"
    selections = {
        "types": "CeWriter CeSize CeFrame CeSpan",
        "strings": "CE_BAD CE_LONG CE_SPACE CE_UNCHANGED ce_width ce_scalar ce_valid ce_rank "
                   "ce_writer ce_byte ce_copy ce_put ce_match ce_length ce_index_of",
        "calls": "ce_round_op ce_math",
        "numbers": "CE_NAN CE_INF CE_ABS ce_uint ce_numeric",
        "format": "ce_digits",
        "value": "ce_end ce_value_len ce_valid_value ce_word ce_value_number ce_text_cmp ce_checked_length ce_check_value",
        "locale": "ce_is ce_part ce_piece",
        "record": "ce_hex",
        "debug_ranges": "CE_DEBUG_RANGES",
        "traps": "CE_QDEBUG CE_RDEBUG ce_debug_escape ce_debug_string ce_debug_leaf ce_debug_cause ce_site_debug",
        "bounds": "ce_container ce_add ce_size ce_add_value",
        "wire": "CE_WIDTH CE_ARITY CE_OP_NAMES ce_name ce_named ce_roster ce_jump_op ce_instruction ce_failure ce_lower",
        "handles": "ce_alias",
        "lib": "CE_WORDS CE_TRAPS ce_refused ce_debug_trap ce_frame ce_init ce_merge",
        "expressions": "ce_rem ce_push ce_push_bool ce_push_number ce_dup ce_collection_size "
                       "ce_collect ce_nth ce_compare ce_equal ce_wire ce_cursor ce_callback_end ce_branch ce_expression",
        "callback": "CE_CALLBACK_WORDS ce_begin ce_callback",
    }
    # Scalar and text results of collection and string calls. Keep the
    # evaluator's exact argument, fuel, UTF-16 and result conventions.
    selections["types"] += " CeCursor ce_dec_Decimal ce_dec_Width CeDigits"
    selections["value"] += " ce_list_head ce_bool"
    selections["calls"] += (
        " ce_call_text ce_num_out ce_bool_out CE_ITER ce_charge ce_parse ce_maybe ce_trim "
        "ce_js_space ce_uri CE_PATH ce_write_call CE_RANGE_ERROR ce_items")
    selections["strings"] += (
        " ce_split ce_settle ce_emit ce_unit ce_next ce_pieces ce_replace_all "
        "ce_substitute ce_slice ce_clamp ce_escape")
    selections["decimal"] = (
        "ce_dec_read_decimal ce_dec_decimal_slow ce_dec_exact ce_dec_compare ce_dec_shift "
        "ce_dec_halve ce_dec_subtract ce_dec_scale10 ce_dec_multiply ce_dec_medium "
        "ce_dec_inverse ce_dec_decimal_fast ce_dec_bad_decimal ce_dec_special ce_dec_format_width")
    selections["lists"] = (
        "ce_sort ce_before ce_list_concat ce_list_slice ce_range ce_join ce_find "
        "ce_flat ce_flat_len ce_sum")
    selections["numbers"] += (
        " ce_number ce_places ce_digit ce_shortest ce_round_digits ce_roundtrip ce_exact_digits")
    # Select only the dependencies of the two deterministic kernels.
    # Preserve the upstream copyright notices in generated K units.
    base = root.parents[1] / "base/libm"
    chunks = []
    for module, names in [
        ("cube", "base_m_abs"),
        ("power", "base_m_ldexp"),
        ("trig", "BaseMathReduced BaseMathAnglePart BaseMathTriple BASE_M_TWO_OVER_PI "
                 "base_m_chunk base_m_distill base_m_leading base_m_angle_term base_m_compress "
                 "base_m_large_angle base_m_reduce base_m_sincos"),
        ("elementary", "base_sin base_cos"),
    ]:
        source = (base / (module + ".lsrk")).read_text()
        chunks.append(re.match(r"(?://[^\n]*\n)*", source)[0])
        for name in names.split():
            block, = re.findall(r"^(?:pub )?(?:fn|const|record) " + name +
                                r"\b[^\n]*(?:\n[\t ]+[^\n]*)*", source, re.M)
            chunks.append(block.removeprefix("pub "))
    for module, names in selections.items():
        source = (root / (module + ".lsrk")).read_text()
        blocks = re.split(r"(?=^(?:pub )?(?:fn|record|const) )", source, flags=re.M)
        for name in names.split():
            block, = [b for b in blocks if re.match(r"(?:pub )?(?:fn|record|const) " + name + r"\b", b)]
            chunks.append(block.replace("@export_abi\n", ""))
    return "\n".join(chunks)


def clock_helpers(root):
    """Use the same clock declarations as the whole-plan join."""
    paths = ["vendor/base/libm/integral", "vendor/base/libm/remainder",
             "vendor/num/records", "vendor/num/writer", "vendor/num/date",
             "clocks/timers", "clocks/format", "clocks/live_time"]
    # The clock provider now calls the same decimal display routine
    # already supplied once by the crate join.
    base = root.parent / "vendor/base"
    number = (base / "number.lsrk").read_text().removeprefix(
        'from "fields.lsrk" import base_Decimal, base_Width\n')
    return "\n".join([(base / "fields.lsrk").read_text(), number,
                      *((root.parent / (name + ".lsrk")).read_text() for name in paths)])


def mounted_regions():
    """Publish the complete vendored sites implementation and its prerequisites."""
    import re
    vendor = Path(__file__).resolve().parents[2] / "vendor"
    chunks = []
    for path, names in [
        ("engine/core/types", ("CoreSlotId", "core_slot_id_bits")),
        ("plan/reader", ("plan_utf8",)),
        ("engine/core-regions/components", ("CR_NONE",)),
    ]:
        source = (vendor / (path + ".lsrk")).read_text()
        for name in names:
            block, = re.findall(r"^(?:pub )?(?:fn|record|const) " + name + r"\b[^\n]*(?:\n[\t ]+[^\n]*)*", source, re.M)
            chunks.append(block)
    chunks.append((vendor / "engine/core-regions/mounted.lsrk").read_text())
    return "\n".join(chunks)


def unit_declarations():
    source = (Path(__file__).resolve().parents[2] / "vendor/engine/core/geometry/env.lsrk").read_text()
    import re
    for name in ("core_env_dimension", "core_env_units"):
        block, = re.findall(r"^(?:pub )?fn " + name + r"\b[^\n]*(?:\n[\t ]+[^\n]*)*", source, re.M)
        yield block


def region_declarations():
    for block in unit_declarations():
        yield "vendor/engine/core/geometry/env.lsrk", block
    import re
    vendor = Path(__file__).resolve().parents[2] / "vendor"
    for path, name in [
        *(("engine/core/fields/display.lsrk", name) for name in
          ("CORE_STRING_TEST_ID", "CORE_FIELD_STRING", "CORE_FIELD_TEXT", "core_field_unsets_on_refusal")),
        ("engine/core-regions/mounted.lsrk", "cr_handler"),
        ("engine/core/geometry/points.lsrk", "core_point_value"),
        ("engine/core-regions/template.lsrk", "cr_next"),
        ("plan/reader.lsrk", "plan_utf8"),
    ]:
        source = (vendor / path).read_text()
        block, = re.findall(r"^(?:pub fn|const) " + name + r"\b[^\n]*(?:\n[\t ]+[^\n]*)*", source, re.M)
        yield str(Path("vendor") / path), block


def location_declarations():
    root = Path(__file__).resolve().parents[2] / "vendor"
    for path in [*sorted((root / "location").glob("*.lsrk")), root / "engine/core-route/declarations.lsrk"]:
        # These providers indent with two spaces. A single K source
        # must use one indentation convention throughout the file.
        import re
        source = path.read_text().replace("@export_abi\n", "")
        yield str(path.relative_to(root.parent)), re.sub(
            r"^(?:  )+", lambda m: "\t" * (len(m[0]) // 2), source, flags=re.M)


def frame_declarations():
    import re
    vendor = Path(__file__).resolve().parents[2] / "vendor/plan"
    for module, names in [
        ("types", "PlanBytes PlanRange PlanTable PlanCode PlanResourcePagesRow PlanComponentDefFramesRow PlanComponentUseFramesRow PlanComponentUseActionsRow"),
        ("schema/wire", "plan_schema_wire_size plan_rows_new plan_rows_lent plan_schema_little plan_schema_wire_row"),
        ("schema/rows", "plan_rows_fits plan_rows_get"),
        ("generated/typed", "PLAN_TABLE_COMPONENT_DEF_FRAMES PLAN_LAYOUT_COMPONENT_DEF_FRAMES "
                            "PLAN_TABLE_COMPONENT_USE_FRAMES PLAN_LAYOUT_COMPONENT_USE_FRAMES "
                            "PLAN_LAYOUT_COMPONENT_USE_ACTIONS plan_component_def_frames_read "
                            "plan_component_use_frames_read plan_component_use_actions_read"),
        ("generated/typed", "PLAN_TABLE_RESOURCE_PAGES PLAN_LAYOUT_RESOURCE_PAGES plan_resource_pages_read"),
        ("semantics/topology", "plan_pagination"),
        ("semantics/components", "plan_component_action_prop plan_use_frame"),
    ]:
        source = (vendor / (module + ".lsrk")).read_text()
        for name in names.split():
            block, = re.findall(r"^(?:pub )?(?:fn|record|const) " + name + r"\b[^\n]*(?:\n[\t ]+[^\n]*)*", source, re.M)
            yield "vendor/plan/" + module + ".lsrk", block


def fault_declarations():
    """Use the core's error variants and allocation rules for both sites."""
    vendor = Path(__file__).resolve().parents[2] / "vendor/engine/core"
    types = (vendor / "types.lsrk").read_text()
    yield "vendor/engine/core/scene/host.lsrk", (vendor / "scene/host.lsrk").read_text().replace("@export_abi\n", "")
    for start, end in [("const CORE_OK:", "fn core_fault_code("),
                       ("fn core_fault(code:", "// Indices are local"),
                       ("record CoreSpan:", "record CoreText:"),
                       ("sum CoreValueError:", "// Descriptors are supplied")]:
        yield "vendor/engine/core/types.lsrk", types[types.index(start):types.index(end, types.index(start))]
    bits = (vendor / "lead/action_bits.lsrk").read_text()
    yield "vendor/engine/core/lead/action_bits.lsrk", bits[bits.index("fn core_action_error("):]
    yield "vendor/engine/core/lead/action.lsrk", (vendor / "lead/action.lsrk").read_text()


def data_declarations():
    import re
    vendor = Path(__file__).resolve().parents[2] / "vendor/engine/core-data"
    for module, names in [
        ("lib", "CD_PAGE_CELLS cd_cell cd_finite"),
        ("polls", "CD_INF"),
        ("types", "CdField"),
        ("fields", "cd_eq cd_empty_field cd_field"),
        ("host_facts", "cd_host_reads_window"),
        ("viewport", "cd_viewport_with_host_body cd_viewport_from_points cd_viewport_from_env cd_viewport_resize"),
    ]:
        path = vendor / (module + ".lsrk")
        source = path.read_text()
        for name in names.split():
            block, = re.findall(r"^(?:pub )?(?:fn|record|const) " + name + r"\b[^\n]*(?:\n[\t ]+[^\n]*)*", source, re.M)
            yield "vendor/engine/core-data/" + path.name, block


def runner_declarations():
    # The bytecode group supplies these same declarations to the joined graph.
    import re
    vendor = Path(__file__).resolve().parents[2] / "vendor/plan"
    for module, names in [
        ("types", "PLAN_NONE"),
        ("semantics/sources", "PLAN_RUNNER_OWNED_SOURCES plan_semantics_words plan_runner_owned_source"),
    ]:
        source = (vendor / (module + ".lsrk")).read_text()
        for name in names.split():
            block, = re.findall(r"^(?:pub )?(?:fn|const) " + name + r"\b[^\n]*(?:\n[\t ]+[^\n]*)*", source, re.M)
            yield block


def shared_declarations():
    # Executable imports cannot be used by --owner. Preserve the same
    # bodies that ordinary clients import from the shared modules.
    folder = Path(__file__).resolve().parents[2] / "shared"
    for filename in ("value_tags.lsrk", "pane_types.lsrk", "panes.lsrk", "step_types.lsrk", "steps.lsrk", "settings_types.lsrk", "settings.lsrk", "admission_types.lsrk", "admission.lsrk",
                     "image_types.lsrk", "image.lsrk", "guard_types.lsrk", "guards.lsrk", "run_types.lsrk", "run.lsrk", "hook_types.lsrk", "hooks.lsrk",
                     "derive_types.lsrk", "derives.lsrk", "demands.lsrk", "view_types.lsrk", "views.lsrk", "before_types.lsrk", "before.lsrk", "prepared_types.lsrk", "prepared.lsrk",
                     "timer_types.lsrk", "timer_table.lsrk", "boot_error.lsrk", "bound_types.lsrk", "bound.lsrk", "mounted.lsrk", "region_dispatch.lsrk",
                     "live_types.lsrk", "live.lsrk", "context.lsrk", "presentation.lsrk", "intent_types.lsrk", "intents.lsrk",
                     "write_types.lsrk", "writes.lsrk", "state_types.lsrk", "mounted_state.lsrk"):
        path = folder / filename
        source = path.read_text()
        # Shared modules import only siblings and the frozen root types.
        # Both sets of declarations are emitted once in the joined source.
        while source.startswith('from "'):
            line, source = source.split("\n", 1)
            module = line.split('"')[1]
            # The owner already joins ce_merge and base_sort64 from
            # their upstream modules in evaluator() and implementation().
            if (filename, line) in {
                ("region_dispatch.lsrk", 'from "links.lsrk" import cp_links_forest'),
                ("demands.lsrk", 'from "order.lsrk" import base_sort64'),
                ("demands.lsrk", 'from "eval.lsrk" import ce_merge'),
            }:
                continue
            if module != 'types.lsrk' and not (folder / module).is_file():
                raise ValueError(f"{path} imports an unknown shared module {module}")
        # Arena loans stay inside a single wasm invocation. Sibling
        # clients import them, but the standalone join must keep them local.
        if filename == "timer_table.lsrk":
            source = source.replace("pub fn cp_timer_", "fn cp_timer_")
        if filename == "live.lsrk":
            source = source.replace("pub fn cp_live_", "fn cp_live_")
        if filename in ("value_tags.lsrk", "panes.lsrk", "steps.lsrk", "guards.lsrk", "prepared.lsrk", "intents.lsrk", "writes.lsrk", "mounted_state.lsrk", "hooks.lsrk", "derives.lsrk"):
            source = source.replace("pub fn ", "fn ")
        yield "shared/" + filename, source


def timer_owner():
    """Only clock validation and the table are needed in the optional owner."""
    import re
    root = Path(__file__).resolve().parents[1]
    clocks = (root.parent / "clocks/timers.lsrk").read_text()
    valid, = re.findall(r"^fn cp_clocks_valid\([^\n]*(?:\n[\t ]+[^\n]*)*", clocks, re.M)
    table = [body for name, body in shared_declarations() if name.startswith("shared/timer_")]
    return "\n".join([*table, valid, (root / "timer_table.lsrk").read_text(),
                      (root / "timer_owner.lsrk").read_text()])


def live_owner():
    """Keep clock publication independent from the session's optional timer table."""
    import re
    root = Path(__file__).resolve().parents[1]
    clocks = (root.parent / "clocks/live_time.lsrk").read_text()
    helpers = []
    for name in ("CP_CLOCKS_WORDS", "CP_CLOCKS_BYTES", "cp_clocks_capacity",
                 "cp_clocks_before", "cp_clocks_layout", "cp_live_times_due"):
        block, = re.findall(r"^(?:pub )?(?:fn|const) " + name + r"\b[^\n]*(?:\n[\t ]+[^\n]*)*", clocks, re.M)
        helpers.append(block)
    shared = [body for name, body in shared_declarations() if name.startswith("shared/live")]
    return "\n".join([(root / "live_store.lsrk").read_text().splitlines()[0],
                       *shared, *helpers, (root / "live_store.lsrk").read_text().split("\n", 1)[1],
                       (root / "live_owner.lsrk").read_text()])


def implementation():
    root = Path(__file__).resolve().parents[1]
    fragments = (root / "join.txt").read_text().splitlines()
    base = (root / "../vendor/base/text.lsrk").read_text()
    chunks = [(root / "../types.lsrk").read_text(), base[base.index("pub fn base_scalar("):base.index("// Case data")]]
    chunks.append(base.split("@export_abi")[1])
    chunks.append(base[base.index("// Case data"):base.index("pub fn base_alphabetic(")]
                  .replace("@export_abi\n", ""))
    chunks.append(evaluator())
    order = (root / "../vendor/base/order.lsrk").read_text()
    chunks.append(order[:order.index("@export_abi\npub fn base_lower32")])
    chunks.append(order[order.index("fn base_less64("):order.index("@export_abi\npub fn base_lower64")])
    links = (root.parent / "links/links.lsrk").read_text().splitlines()
    for flag in ["CP_LINKS_STATEFUL", "CP_LINKS_ROOT_FONT", "CP_LINKS_BOUND_STYLE", "CP_LINKS_PAGINATED", "CP_LINKS_SCHEDULED", "CP_LINKS_WINDOWS", "CP_LINKS_TIMERS", "CP_LINKS_MOUNTED_STYLE", "CP_LINKS_BORDERS", "CP_LINKS_NONE", "CP_LINKS_PROPERTY_WORDS", "CP_LINKS_LISTS", "CP_LINKS_IMAGES", "CP_LINKS_CONTROLS"]:
        line, = [v for v in links if v.startswith("const " + flag + ":")]
        chunks.append(line)
    # The full join already contains the lists helpers. The session
    # fixture only needs the binding predicate and its table offsets.
    import re
    region_select = (root.parent / "links/regions.lsrk").read_text()
    for name in ("cp_links_selected_regions", "cp_links_selects_list"):
        block, = re.findall(r"^pub fn " + name + r"\b[^\n]*(?:\n[\t ]+[^\n]*)*", region_select, re.M)
        chunks.append(block)
    for name in ("cp_links_forest", "cp_links_kept", "cp_links_admits", "cp_links_route"):
        block, = re.findall(r"^(?:pub )?fn " + name + r"\b[^\n]*(?:\n[\t ]+[^\n]*)*", "\n".join(links), re.M)
        chunks.append(block)
    for module, names in [
        ("keys", "CP_LISTS_VIRTUALIZED CP_LISTS_SEMANTIC_TAG"),
        ("options", "cp_lists_node cp_lists_binding cp_lists_first cp_lists_end cp_lists_true cp_lists_enabled"),
    ]:
        source = (root.parent / "lists" / (module + ".lsrk")).read_text()
        for name in names.split():
            block, = re.findall(r"^(?:fn|const) " + name + r"\b[^\n]*(?:\n[\t ]+[^\n]*)*", source, re.M)
            chunks.append(block)
    # The full join contains the data group. The session ABI needs
    # only its carry eligibility and structural type declarations.
    reload = (root.parent / "data/terminal_reload.lsrk").read_text()
    for name in ("CP_DATA_NONE", "cp_data_types_compatible", "cp_session_data_snapshot", "cp_data_modals", "cp_data_match_resource"):
        block, = re.findall(r"^(?:pub )?(?:fn|const) " + name + r"\b[^\n]*(?:\n[\t ]+[^\n]*)*", reload, re.M)
        chunks.append(block)
    # The complete graph already links the styles group. Session
    # projects these dependencies for its stand-alone ABI as well.
    for module, names in [
        ("vendor/engine/core/fonts/range", "CORE_FONT_SIZE_END CORE_FONT_REFUSED core_range_font_size"),
        ("vendor/num/lib", "num_is_css_number num_css num_css_f64 num_css_percent"),
        ("styles/resolve", "cp_styles_exact"),
        ("admission/direct", "cp_direct"),
        ("admission/selection", "cp_needs_session cp_admission_usage cp_admission_driver"),
        ("rows/append", "cp_rows_alias cp_rows_has cp_rows_lengths"),
        ("rows/page_views", "cp_rows_projections"),
        ("rows/runs", "CP_ROWS_NONE"),
        ("vendor/engine/core-data/projection", "cd_length_index"),
        ("vendor/plan/code/unsettled", "plan_code_derive"),
        ("vendor/plan/code/layout", "PLAN_CODE_LAYOUT"),
        ("vendor/plan/types", "plan_code_fit"),
        ("admission/support", "cp_needs_data cp_uses_data"),
        ("admission/links", "cp_sets_root_font"),
        ("data/delivered", "CP_DATA_DELIVERED"),
        ("data/data", "cp_data_mutation_cell cp_data_failure_cell"),
        ("styles/splits", "cp_styles_fit_content cp_styles_column_units cp_styles_pane_apply"),
        ("styles/root_font", "cp_styles_readers cp_styles_effective cp_styles_resized cp_styles_font_new cp_styles_stage cp_styles_commands"),
    ]:
        source = (root.parent / (module + ".lsrk")).read_text()
        for name in names.split():
            block, = re.findall(r"^(?:pub )?(?:fn|const) " + name + r"\b[^\n]*(?:\n[\t ]+[^\n]*)*", source, re.M)
            chunks.append(block)
    chunks.append((root.parent / "rows/vendor/plan/rows_page.lsrk").read_text())
    chunks.append((root.parent / "vendor/num/decimal.lsrk").read_text())
    geometry = (root / "../vendor/route/geometry.lsrk").read_text()
    hinge = geometry[geometry.index("pub fn route_hinge"):geometry.index("pub fn test_route_crease")]
    chunks.append(hinge.replace("\n  ", "\n\t"))
    chunks.extend(code for _, code in shared_declarations())
    chunks.extend(runner_declarations())
    chunks.extend(code for _, code in frame_declarations())
    chunks.extend(code for _, code in location_declarations())
    chunks.extend(code for _, code in data_declarations())
    chunks.extend(code for _, code in fault_declarations())
    chunks.extend(code for _, code in value_declarations())
    chunks.append((root / "../bytecode/scan.lsrk").read_text())
    chunks.extend(code for _, code in region_declarations())
    chunks.append(clock_helpers(root))
    for path in fragments:
        if path not in ("owner.lsrk", "timer_owner.lsrk", "live_owner.lsrk"):
            chunks.append("\n".join(line for line in (root / path).read_text().splitlines()
                                    if not line.startswith('from "types.lsrk" import ')))
    return "\n".join(chunks) + "\n"


def private_tests():
    sample = Path("../shared/mounted_state_tests.lsrk").read_text()
    helper = sample[sample.index("fn cp_sample_state("):sample.index("pub fn test_cp_state_products(")]
    return helper + "\n".join(Path("oracle", name).read_text() for name in ("private.lsrk", "transaction_private.lsrk", "command_private.lsrk", "setting_private.lsrk", "boot_private.lsrk", "image_trace.lsrk", "run_trace.lsrk", "boot_trace.lsrk", "program_trace.lsrk", "page_mount.lsrk", "timer_private.lsrk", "style_trace.lsrk", "region_private.lsrk", "clock_trace.lsrk", "write_private.lsrk", "state_trace.lsrk"))


def tests(data):
    traces = defaultdict(bytearray)
    parameters = bytearray()
    urls = bytearray()
    plan = None
    largest_table = largest_value = 0
    for line in data.splitlines():
        name, op, key, payload, arg, status, result = line.split("\t")
        key = bytes.fromhex(key)
        payload, arg, result = ([int(x) for x in v.split(",") if x != "-"] for v in [payload, arg, result])
        if op == "98":
            assert name == "canonical_url" and len(arg)==1 and not result and status in ("0","2")
            if plan is None:
                plan = payload
            assert plan == payload and len(key) >= arg[0]
            urls.extend(bytes([arg[0], len(key)-arg[0], int(status)]))
            urls.extend(key)
            continue
        if op in ("70", "75"):
            # Variable-size projections exercise the public typed ABI directly.
            assert name in ("param_values", "candidate_values") and status == "0" and len(result) == (2 if op == "75" else 1)
            ty, rows, prefix, size = arg[:4]
            kind = arg[4] if op == "75" else 0
            width = len(key) - prefix - size
            assert rows <= len(payload) and width >= 0
            parameters.extend(struct.pack("<9I", ty, rows, prefix, size, len(payload), width, result[0], kind, result[1] if kind else 0))
            for word in payload:
                parameters.extend(struct.pack("<I", word))
            parameters.extend(key)
            largest_table = max(largest_table, len(payload))
            largest_value = max(largest_value, size)
            continue
        assert len(payload) <= 48 and len(arg) <= 10 and len(result) <= 10
        frame = traces[name]
        frame.extend([int(op), len(key), len(payload), len(arg), int(status), len(result)])
        frame.extend(key)
        for word in payload + arg + result:
            frame.extend(struct.pack("<Q", word))
    import sys
    sys.path.insert(0, str(Path("../oracle").resolve()))
    from owner_replay import native_fields
    code = native_fields(Path("oracle/replay.lsrk").read_text(), "owner.lsrk",
                         "cp_session_send_regions", {"region": "cp_mounted_empty", "s": "cp_session_empty", "settings": "cp_session_no_settings"})
    timer = Path("timer_owner.lsrk").read_text().splitlines()
    assert timer[0] == "owner CpTimerStore:" and timer[1].startswith("\ttimers:")
    code = code.replace("\tvar admitted:", "\tvar " + timer[1].strip() + "\n\tvar admitted:")
    loan = timer[-1].strip().removeprefix("return ")
    loan = loan.replace("args:,", "args: args.as_slice().take(n),").replace("edit msg:)", "edit msg: msg.as_mut_slice())")
    check = "\t\tif answer!=status:"
    assert code.count(check) == 1
    code = code.replace(check, "\t\tif answer==137: answer=" + loan + "\n" + check)
    for name, sequence in traces.items():
        literal = "".join(f"\\x{b:02x}" for b in sequence)
        code += f'\npub fn test_cp_session_{name}() -> u32:\n\tfacets no_gc, fuel\n\treturn cp_session_replay(b"{literal}")\n'
    if parameters:
        case = Path("oracle/param_replay.lsrk").read_text()
        literal = "".join(f"\\x{b:02x}" for b in parameters)
        code += "\n" + case.replace("PARAMETER_DATA", literal).replace(
            "TABLE_WORDS", str(largest_table)).replace("VALUE_BYTES", str(largest_value)).replace(
            "STACK_WORDS", str(3 * (largest_value + 1)))
    if urls:
        case = Path("oracle/url_replay.lsrk").read_text()
        literal = "".join(f"\\x{b:02x}" for b in urls)
        wire = "".join(f"\\x{b:02x}" for word in plan for b in struct.pack("<I", word))
        code += "\n" + case.replace("PLAN_DATA", wire).replace("PLAN_WORDS", str(len(plan))).replace("URL_DATA", literal)
    return Path("oracle/admission_trace.lsrk").read_text() + "\n" + code + private_tests(), len(traces) + int(bool(parameters)) + int(bool(urls))


def portable(data):
    # Scalar projection of the same launches and modal requests. There
    # is no arena in the standalone wasm module.
    source = ('from "clock.lsrk" import cp_session_launchable, cp_session_mount\n'
              'from "turns.lsrk" import cp_session_bounds\n')
    lines = ["pub fn test_cp_portable() -> bool:", "\tfacets no_gc, fuel",
             "\tvar msg: FixedArray[u64,10]=fixed_new()"]
    mounted = {}
    count = 0
    for row in data.splitlines():
        name, op, _, _, args, status, result = row.split("\t")
        if op == "0":
            bits, column, needs, selection = args.split(",")
            lines.append(f"\tif cp_session_launchable(now_bits: {bits}, column: {column}!=0)!={status}: return false")
            if status == "0":
                mounted[name] = ["false", "true"][int(result.split(",")[1])]
                lines.append(f"\tif cp_session_mount(selection: {selection}, needs: {needs}!=0)!={mounted[name]}: return false")
        elif op == "18":
            for i, word in enumerate(args.split(",")):
                lines.append(f"\tmsg[{i}]={word}")
            lines.append(f"\tif cp_session_bounds(mounted: {mounted[name]}, edit msg: msg.as_mut_slice())!={status}: return false")
            lines.append(f"\tif msg[0]!={result}: return false")
        else:
            continue
        count += 1
    return source + "\n" + "\n".join(lines) + "\n\treturn true\n", count


def value_declarations():
    """Take the plan reader, value pool, writer and release path verbatim."""
    import re
    vendor = Path(__file__).resolve().parents[2] / "vendor"
    names = {}
    modules = ("types", "reader", "writer", "values/slots", "values/scalar",
               "values/shared", "values/text", "values/value", "values/encode")
    for module in modules:
        path = Path("plan") / (module + ".lsrk")
        source = (vendor / path).read_text()
        for match in re.finditer(r"^(?:pub )?(?:fn|const|record) (\w+)[^\n]*(?:\n+[\t ]+[^\n]*)*",source,re.M):
            assert match[1] not in names
            names[match[1]] = (str(Path("vendor") / path), match[0])
    pending = ["plan_value_from_bytes", "plan_value_to_bytes", "plan_value_release"]
    chosen = {"PLAN_NONE", "plan_utf8", "PlanBytes", "PlanRange"}
    while pending:
        name = pending.pop()
        if name in chosen:
            continue
        chosen.add(name)
        path, code = names[name]
        for word in re.findall(r"\b(?:plan_\w+|Plan[A-Z]\w+|PLAN_\w+)\b", re.sub("//.*", "", code)):
            if word not in chosen:
                pending.append(word)
        yield path, code
