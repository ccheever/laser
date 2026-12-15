"""Inject faults only into the combined cursor and tree commit operations."""
from pathlib import Path
from seeds import run

tests=Path("joined.lsrk").read_text()+Path(__file__).with_suffix(".lsrk").read_text()
seeds=[
    ("fold_span","idx: arms[index*3]","idx: arms[0]","joint_fold"),
    ("fold_retry","if tail==CS_NONE: return CS_NONE\n  t=work","if tail==CS_NONE: return CS_NONE\n  work=t","joint_fold"),
    ("fold_outer","item[0]=id\n    if index>0","item[0]=span\n    if index>0","joint_fold"),
    ("arm_type","kind: 83, tag: 0, payload: fields","kind: 82, tag: 0, payload: fields","joint_enum"),
    ("some_tuple","kind: 182, tag: 0, payload: fields","kind: 181, tag: 0, payload: fields","joint_option"),
    ("match_retry","tag: done.value, payload: fields.as_slice())\n  if id==CS_NONE: return failed","tag: done.value, payload: fields.as_slice())\n  t=work\n  if id==CS_NONE: return failed","joint_enum"),
    ("value_tag","kind: 51, tag: head.status, n: 3","kind: 51, tag: CS_ST_LET, n: 3","joint_values"),
    ("value_span","span: cs_ex_token_span(tokens:, i: head.value)","span: cs_ex_token_span(tokens:, i: 0)","joint_values"),
    ("value_name","edit buf:, i: head.value)","edit buf:, i: 0)","joint_values"),
    ("value_extent","owner: head.value, first: head.value, last:)","owner: head.value, first: head.value, last: last-1)","joint_values"),
    ("value_retry","first: head.value, last:): return full","first: head.value, last:):\n      p=q\n      return full","joint_values"),
    ("value_failure","logs=count\n    return end\n  let key=cs_ex_name","logs=0\n    return end\n  let key=cs_ex_name","joint_refusal"),
    ("value_write","collection: write)","collection: false)","joint_write"),
    ("command_dotted","p.pos==first+4","p.pos==first+3","joint_commands"),
    ("command_order","x.top=base+frame[0]","x.top=base","joint_commands"),
    ("command_key","tag: 11, a: key, b: expr.value","tag: 10, a: key, b: expr.value","joint_commands"),
    ("send_alias","keys: aliases, names:, context: b","keys: aliases.take(0), names:, context: b","joint_sends"),
    ("send_source","kind: CS_SIDE_SOURCE, owner: first","kind: CS_SIDE_NAME, owner: first","joint_sends"),
    ("send_retry","first: f[11], last: 0): return full","first: f[11], last: 0):\n        p=q\n        return full","joint_sends"),
    ("verb_span","if head.status!=CS_ST_COMMAND: first-=1","if head.status==CS_ST_SEND: first-=1","joint_resources"),
    ("verb_bind","head.status>=CS_ST_SEND and head.status<=CS_ST_RETRY","head.status>=CS_ST_SEND and head.status<CS_ST_RETRY","joint_resources"),
    ("send_bind_error","if send or (head.status","if false or (head.status","joint_call_errors"),
    ("command_colon","return cs_ex_fail(edit x:, code: 112, at: cs_ex_token_span(tokens:, i: p.pos), n:)\n    if ask.status","return cs_ex_fail(edit x:, code: 113, at: cs_ex_token_span(tokens:, i: p.pos), n:)\n    if ask.status","joint_call_errors"),
    ("case_resume","arm.value=pattern.value","arm.value=CS_NONE","joint_enum"),
    ("case_name","multi:, slots:, head:, edit side: maps","multi:, slots:, head: p.pos, edit side: maps","joint_option"),
    ("case_refusal","work.error=cs_ex_token_span(tokens:, i: header.value)","work.error=cs_ex_token_span(tokens:, i: head)","joint_case_errors"),
    ("case_rewind","if work.size==CS_NONE: return full","if work.size==CS_NONE:\n      p=q\n      return full","joint_case_errors"),
    ("case_line","work.size=f[3]\n      work.error","work.size=f[3]+1\n      work.error","joint_case_errors"),
    ("case_maps","maps, edit logs: count)\n  if arm.status","maps, edit logs: count)\n  count=0\n  if arm.status","joint_case_errors"),
]
run(tests,seeds)
