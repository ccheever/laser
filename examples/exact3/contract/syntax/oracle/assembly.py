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
    ("value_failure","logs=count\n    return end","logs=0\n    return end","joint_refusal"),
    ("value_write","collection: write)","collection: false)","joint_write"),
]
run(tests,seeds)
