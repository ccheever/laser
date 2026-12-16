"""Small, reproducible mutation units for independent settlement and layout loans."""
from pathlib import Path
import hashlib
import re
import shutil

from mutations import EDITS
from source import implementation, tests


# Each entry point is independent of the session owner and of other
# traces. Use the same binary fixtures, decoder and comparison as the
# full replay, but retain only the operation under test.
CASES = {
    182: ("resize", ("resize_limits", "resize_masks")),
    183: ("host", ("host_invalid",)),
    184: ("bound_map", ("bound_bad_rows",)),
    185: ("time_turn", ("time_turn_reply",)),
    186: ("route_gate", ("route_gate_reply",)),
    187: ("mutation_step", ("mutation_step_invalid",)),
    188: ("pack_values", ("pack_values_invalid",)),
    189: ("receipts", ("receipt_invalid",)),
    190: ("candidate_stage", ("candidate_stage_invalid",)),
    191: ("precommit", ("precommit_invalid",)),
    192: ("guard_view", ("guard_view_invalid",)),
    193: ("design_site", ("design_site_invalid",)),
    194: ("design_turn", ("design_turn_invalid",)),
    195: ("carry_slot", ("carry_slot_invalid",)),
    196: ("boot_step", ("boot_step_invalid",)),
    197: ("refresh_batch", ("refresh_batch_invalid",)),
    198: ("pane_bank", ("pane_bank_storage", "pane_bank_edges", "pane_bank_truncated")),
    203: ("font_store", ("font_store_invalid",)),
    208: ("font_cmd", ("font_cmd_invalid",)),
    209: ("point_result", ("resize_reply_invalid",)),
    210: ("split_store", ("split_store_invalid",)),
    215: ("layout_step", ("layout_step_invalid",)),
    216: ("event_step", ("event_step_invalid",)),
    217: ("region_position", ("region_position_invalid",)),
    218: ("pane_props", ("pane_props_invalid",)),
    219: ("snapshot_step", ("snapshot_step_invalid",)),
    220: ("failure_step", ("failure_step_invalid",)),
    221: ("book_step", ("book_step_invalid",)),
    222: ("read_step", ("read_step_invalid",)),
    223: ("observer_step", ("observer_step_invalid",)),
    224: ("encode_step", ("encode_step_invalid",)),
    225: ("hook_step", ("hook_step_invalid",)),
    226: ("design_scan", ("design_scan_invalid",)),
    227: ("direct_step", ("direct_step_invalid",)),
    228: ("runtime_step", ("runtime_step_invalid", "runtime_step_depth")),
    229: ("batch_step", ("batch_step_invalid",)),
    230: ("cmdpool_step", ("cmdpool_step_invalid",)),
    231: ("codec_step", ("codec_step_invalid",)),
    232: ("header_step", ("header_step_invalid",)),
    233: ("wide_step", ("wide_step_invalid",)),
    234: ("init_step", ("init_step_invalid",)),
    235: ("program_step", ("program_step_invalid",)),
    236: ("regboot_step", ("regboot_step_invalid",)),
    237: ("fieldboot_step", ("fieldboot_step_invalid",)),
    238: ("publish_step", ("publish_step_invalid",)),
    239: ("attach_step", ("attach_step_invalid",)),
    240: ("bootfinish_step", ("bootfinish_step_invalid",)),
    241: ("router_step", ("router_step_invalid",)),
    242: ("sourcegate_step", ("sourcegate_step_invalid",)),
    243: ("seed_step", ("seed_step_invalid",)),
    244: ("modal_step", ("modal_step_invalid",)),
    245: ("rootderive_step", ("rootderive_step_invalid",)),
    246: ("setup_step", ("setup_step_invalid",)),
    247: ("resource_step", ("resource_step_invalid",)),
}


def unit(source, rows, op, private):
    suite, traces = tests("\n".join(rows))
    raw = Path("oracle/replay.lsrk").read_text()
    replay = raw[raw.index("fn cp_session_replay("):]
    replay = replay[:replay.index("\n\n")]
    start = replay.index("\t\tvar answer:")
    end = replay.index("\t\tif answer!=status:")
    if op in (198, 203, 210, 217, 225):
        # Keep one persistent bank across all messages of each trace.
        setup = "\tvar meta=cp_session_empty()\n\tvar walk: Arena[u64]=arena_new(0)\n"
        dispatch = """		var answer: u32=0
		if op==0:
			meta.ready=true
			meta.mounted=cp_session_mount(selection: as_u32(msg[3]), needs: msg[2]!=0)
			msg[1]=as_u64(meta.mounted)
		else: answer=cp_table_panes(edit s: meta, edit walk:, op:, args: args.as_slice().take(n), edit msg: msg.as_mut_slice())
"""
        if op == 225:
            setup = "\tvar meta=cp_session_empty()\n"
            dispatch = dispatch[:dispatch.index("\t\telse:")] + (
                "\t\telse if op==225: answer=cp_session_hook_step(edit s: meta, edit msg: msg.as_mut_slice())\n"
                "\t\telse: return 98\n")
        if op == 217:
            setup = "\tvar meta=cp_session_empty()\n\tvar region=cp_mounted_empty()\n"
            dispatch = dispatch[:dispatch.index("\t\telse:")] + (
                "\t\telse if op==140: answer=cp_session_region_loan(edit region:, op:, edit msg: msg.as_mut_slice())\n"
                "\t\telse: answer=cp_session_region_position(edit region:, edit s: meta, op:, edit msg: msg.as_mut_slice())\n")
        if op in (203, 210):
            setup = "\tvar meta=cp_session_empty()\n"
            dispatch = dispatch[:dispatch.index("\t\telse:")] + (
                "\t\telse: answer=cp_session_font_store(edit s: meta, op:, edit msg: msg.as_mut_slice())\n")
            if op==210: dispatch=dispatch.replace("cp_session_font_store", "cp_session_split_store")
    else:
        setup = ""
        branch, = re.findall(rf"^\tif op=={op}: return (.+)$", raw, re.M)
        branch = branch.replace("args:,", "args: args.as_slice().take(n),")
        branch = branch.replace("edit msg:)", "edit msg: msg.as_mut_slice())")
        dispatch = f"\t\tif op!={op}: return 98\n\t\tlet answer={branch}\n"
    replay = (replay[:start] + dispatch + replay[end:]).replace(
        "\tvar admitted: FixedArray[u32,6]=fixed_new()\n", setup)
    pattern = r"^(?:pub )?(?:fn|const|record|sum) (\w+)[^\n]*(?:\n+[\t ]+[^\n]*)*"
    decls = {m[1]: m[0] for m in re.finditer(pattern, source + suite, re.M)}
    decls["cp_session_replay"] = replay
    entries = {name for name in decls if name.startswith("test_cp_session_")
               and "cp_session_replay(" in decls[name]}
    assert traces and len(entries) == traces
    entries.update("test_cp_" + name for name in private)
    selected, pending = set(), list(entries)
    while pending:
        name = pending.pop()
        if name in selected:
            continue
        selected.add(name)
        code = re.sub("//.*", "", decls[name])
        pending.extend(token for token in re.findall(r"\b\w+\b", code) if token in decls)
    result = "\n".join(code if name in entries else code.removeprefix("pub ")
                       for name, code in decls.items() if name in selected)
    return result + "\n", len(entries)


def check(run, laser, work, evidence):
    data = Path("oracle/vectors.tsv").read_bytes()
    source = implementation()
    evidence.update(scope="Committed session turn vectors and seeded mutations only",
                    vectors_sha256=hashlib.sha256(data).hexdigest(),
                    implementation_sha256=hashlib.sha256(source.encode()).hexdigest())
    shutil.copyfile("../oracle/wasm.js", work / "wasm.js")
    for op, (stem, private) in CASES.items():
        rows = [line for line in data.decode().splitlines() if line.split("\t", 2)[1] == str(op)]
        if op in (198, 203, 210, 217, 225):
            rows = [line for line in data.decode().splitlines() if line.startswith(stem + "_")]
        code, count = unit(source, rows, op, private)
        path = work / (stem + ".lsrk")
        path.write_text(code)
        run(2, laser, "test", path.name, operation=op, observations=len(rows))
        if evidence["rungs"]["2"][-1]["passed"] != count:
            raise ValueError(f"{stem} missing tests")
        run(1, laser, "build", path.name, "--release", "--lean", "--target=wasm32", "--wasm-ld-arg=-zstack-size=262144", "-o", stem+".wasm")
        run(2, "node", "wasm.js", stem+".wasm", "--suite", path.name, str(count), target="wasm32")
        for seed, (before, after) in EDITS.items():
            if not seed.startswith(stem + "_"):
                continue
            if source.count(before)!=1 or code.count(before)!=1:
                raise ValueError(seed)
            mutated = work / f"mut_{seed}.lsrk"
            mutated.write_text(code.replace(before, after))
            run(2, laser, "test", mutated.name, seed=seed)
