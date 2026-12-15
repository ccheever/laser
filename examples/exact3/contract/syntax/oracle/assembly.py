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
]
run(tests,seeds)
