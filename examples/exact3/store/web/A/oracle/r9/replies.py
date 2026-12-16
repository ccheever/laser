"""Inject different, representable replies after successful K calls."""

# Alter only one channel. Status changes use documented variants.
replies = {
    "sw_file_error": "out_ret=6;",
    "sw_word": "dst[0]^=1;",
    "sw_a_u32_at": "value[0]^=1;",
    "sw_a_u64_at": "value[0]^=1;",
    "sw_wide_new": "tables[0]^=1;",
    "sw_corrupt": "tables[0]^=1;",
    "sw_a_form": "if op==1 {out_ret=1;}",
    "sw_a_decode_extent": "out_ret=0;",
    "sw_kind": "out_ret=2;",
    "sw_read_work": "totals[0]^=1;out_ret^=1;",
    "sw_ieee_instructions": "out_ret=!out_ret;",
    "sw_a_register": "if out_ret!=0 {request[1]^=1;}",
    "sw_a_stream": "if out_ret==0 {state[2]^=1;}",
    "sw_read_selector": "ids[0]^=1;",
    "sw_log_name": "dst[0]=98;",
    "sw_read_layout": "fields[0]^=1;",
    "sw_read_slot": "s[0]^=1;",
    "sw_read_head": "s[0]^=1;",
    "sw_a_open_slots": "slots[182]^=1;",
    "sw_manifest_files": "fields[0]^=1;",
    "sw_validate_options": "out_ret=1;",
    "sw_fits": "out_ret=!out_ret;",
}
for name in "sw_header sw_native_header sw_entry_header sw_encode_entry sw_a_copy sw_slot_bytes sw_layout_slot_bytes sw_selector_bytes sw_run_header sw_manifest_shown sw_manifest_with sw_manifest_logs".split():
    replies[name]="dst[0]^=1;"
for name in "sw_slots_version sw_slots_length sw_validate_epoch sw_run_file".split():
    replies[name]="out_ret=131083;"


def instrument(text, symbols):
    for key in sorted(symbols):
        edit=replies.get(key,"out_ret^=1;")
        start=text.index("pub fn "+key+"(")
        end=text.index("    Ok(out_ret)",start)
        assert "LaserError::from_status(st)?;" in text[start:end] and "\n}" not in text[start:end]
        text=text[:end]+f'    if crate::change("{key}") {{ {edit} }}\n'+text[end:]
    return text
