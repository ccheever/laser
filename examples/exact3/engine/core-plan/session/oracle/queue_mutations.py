QUEUE_EDITS = {
    "cmdpool_step_live": ("if live: list=cp_runtime_decode", "if not live: list=cp_runtime_decode"),
    "cmdpool_step_loan": ("if live and (text!=0 or length==0)", "if live and text!=0"),
    "cmdpool_step_arity": ("data.read_u32_le(pos+1)!=arity", "data.read_u32_le(pos+1)==arity"),
    "cmdpool_step_policy": ("first: s.command_loan, live:)", "first: s.command_loan, live: false)"),
    "cmdpool_step_body": ("fields[1]=list.payload", "fields[1]=0"),
    "cmdpool_step_row": ("msg[dst+2+i]=bits", "msg[dst+2+i]=bits>>8"),
    "cmdpool_step_release": ("if handle!=0:\n\t\t\tif not plan_value_release", "if handle==0:\n\t\t\tif not plan_value_release"),
}
