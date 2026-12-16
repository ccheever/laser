QUEUE_EDITS = {
    "cmdpool_step_live": ("if live: list=cp_runtime_decode", "if not live: list=cp_runtime_decode"),
    "cmdpool_step_loan": ("if live and (text!=0 or length==0)", "if live and text!=0"),
    "cmdpool_step_arity": ("data.read_u32_le(pos+1)!=arity", "data.read_u32_le(pos+1)==arity"),
    "cmdpool_step_policy": ("first: s.command_loan, live:)", "first: s.command_loan, live: false)"),
    "cmdpool_step_body": ("fields[1]=list.payload", "fields[1]=0"),
    "cmdpool_step_row": ("msg[dst+2+i]=bits", "msg[dst+2+i]=bits>>8"),
    "cmdpool_step_release": ("if handle!=0:\n\t\t\tif not plan_value_release", "if handle==0:\n\t\t\tif not plan_value_release"),
}

QUEUE_EDITS.update({
    "codec_step_depth": ("if msg.len<69: return 8", "if msg.len<68: return 8"),
    "codec_step_tag": ("if plan_value_tag(root)==255: return false", "if plan_value_tag(root)!=255: return false"),
    "codec_step_release": ("return plan_value_release(edit slots:, cells:, v: root)", "return false"),
    "codec_step_bytes": ("edit w:, s: text): return 6", 'edit w:, s: b""): return 6'),
    "codec_step_f64": ("edit w:, raw: bits): return 6", "edit w:, raw: 0): return 6"),
    "codec_step_word": ("edit w:, u: as_u32(bits)): return 6", "edit w:, u: 1): return 6"),
})
