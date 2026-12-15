"""Inject faults only into the combined cursor and tree commit operations."""
import gzip
from pathlib import Path
import sys
from seeds import run

# The cursor check regenerates these two constants from the Rust oracle.
# Here every item runs through the actual expression and statement owners.
fixture = Path(__file__).parent / "vectors/repairs.lsrk.gz"
with gzip.open(fixture,"rt") as source:
    captures=[s for s in source if s.startswith(("const CS_CURSOR_BRANCHES:", "const CS_CURSOR_MATCHES:"))]
assert len(captures)==2
body="".join(captures)+Path(__file__).with_suffix(".lsrk").read_text()
if sys.argv[1:]==["--prepare"]:
    Path("assembled.lsrk").write_text(Path("graph.lsrk").read_text()+body)
    sys.exit(0)
tests=Path("joined.lsrk").read_text()+body
seeds=[
    ("control_if_depth","p.stmt_depth=f.depth-1","p.stmt_depth=f.depth","joint_controls_branches"),
    ("control_first","let first=f.items==f.base+8","let first=false","joint_controls_branches"),
    ("control_else","count: x.top-f.items","count: x.top-f.items+1","joint_controls_branches"),
    ("control_match_kind","f.multi=cs_p_is_enum_match_ahead(p:, tokens:, text:)","f.multi=false","joint_controls_matches"),
    ("control_match_arm","at=cs_ex_token_span(tokens:, i: f.site)","at=cs_ex_token_span(tokens:, i: f.head)","joint_controls_matches"),
    ("control_match_slots","slots[i]=stk[f.base+5+i]","slots[i]=CS_NONE","joint_controls_matches"),
    ("control_match_skip","retain: f.phase==CS_AC_ARMS and not f.multi","retain: false","joint_controls_matches"),
    ("nested_skip_tree","if not retain: x.tree=saved.tree","if false: x.tree=saved.tree","joint_nested_discard"),
    ("nested_skip_side","x.logs=saved.expr","x.logs=0","joint_nested_discard"),
    ("nested_skip_maps","logs=saved.maps","logs=0","joint_nested_discard"),
    ("nested_skip_error","saved: f.disabled, retain: false","saved: f.disabled, retain: true","joint_nested_discard"),
    ("nested_step","f=pending.at(count)","f=pending.at(0)","joint_nested_retry"),
    ("nested_write","if control and done.status==CS_ACTION_CHILD: return done","if false: return done","joint_nested_write"),
    ("nested_capacity","stk.len-x.top<8","stk.len-x.top<=192","joint_nested_retry"),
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
    ("typed_slot","request: r, type_id: ty, count:, edit params:","request: r, type_id: count, count:, edit params:","joint_signatures"),
    ("typed_return","ret=ty\n      r=cs_p_fn_body","ret=CS_NONE\n      r=cs_p_fn_body","joint_signatures"),
    ("typed_high","rules[off+5]=h.end","rules[off+5]=h.dup","joint_signatures"),
    ("typed_range","rules[off+3]=h.dup","rules[off+3]=h.end","joint_signatures"),
    ("typed_cap","if count>=rules.len/6: return full","if count>=rules.len/6: return cs_decl_full()","joint_signature_loans"),
    ("typed_retry","if placed.status!=CS_OK: return full","if placed.status!=CS_OK:\n          p=q\n          return full","joint_signature_loans"),
    ("typed_error","a[3]=n\n          p=q","a[3]=0\n          p=q","joint_signature_errors"),
    ("typed_refusal","value: work.status)","value: work.size)","joint_signature_errors"),
    ("loan_rows","rows[at+j]=tokens[at+j]","rows[at+j]=tokens[j]","joint_bounds"),
    ("loan_number","if t.kind==CS_T_NUMBER:\n      if t.raw_idx","if t.kind==CS_T_STR:\n      if t.raw_idx","joint_bounds"),
    ("loan_digits","digits.take(origin.end-origin.start)","digits.take(origin.end-origin.start-1)","joint_bounds"),
    ("loan_offsets","rows[at+7]=size\n  return CsResult(status: CS_OK, value: size)","rows[at+7]=0\n  return CsResult(status: CS_OK, value: size)","joint_bounds"),
    ("loan_short","if size==CS_NONE: return CsResult(status: CS_TEXT_FULL, value: 0)\n    rows[at+7]","if size==CS_NONE: return invalid\n    rows[at+7]","joint_bounds"),
    ("route_prior","repairs[index+1]=b","repairs[index+1]=c","joint_effect"),
    ("route_edit","repairs[index+2]=c","repairs[index+2]=b","joint_effect"),
    ("route_clear","maps[pos+3]=0\n    logs+=1","maps[pos+3]=c\n    logs+=1","joint_effect"),
    ("collect_link","links[slot]=i","links[slot]=slot","joint_collect"),
    ("collect_free","p.methods=count-free\n  return CsResult(status: CS_OK, value: used)","p.methods=count\n  return CsResult(status: CS_OK, value: used)","joint_collect"),
    ("collect_block","calls[index+2]=pending[at+4]","calls[index+2]=0","joint_collect"),
    ("collect_name","calls[index]=t.text.start","calls[index]=0","joint_collect"),
    ("collect_offset","edits[k+2]+=used","edits[k+2]+=0","joint_collect"),
    ("collect_empty","if args.start>=args.end: return invalid","if args.start>args.end: return invalid","joint_collect"),
    ("collect_tag","else if kind!=2: return invalid\n  var next_free","else if kind!=1: return invalid\n  var next_free","joint_collect"),
    ("collect_list","kinds[list]!=1: return invalid","kinds[list]==1: return invalid","joint_collect"),
    ("collect_short","count>links.len or pending.len>calls.len","count>links.len and pending.len>calls.len","joint_collect"),
    ("collect_short_text","if changed.status!=0: return changed","if changed.status!=0: return full","joint_collect"),
    ("collect_range","calls[index+3]=lo","calls[index+3]=0","joint_collect"),
    ("collect_method","var next_method=free","var next_method=0","joint_collect"),
    ("collect_bit","token>=p.tokens or pending[at+4]>1","token>=p.tokens or pending[at+4]>2","joint_collect"),
    ("collect_busy","if p.free!=0 or p.methods!=0 or pending.len%5","if p.free!=0 and p.methods!=0 or pending.len%5","joint_collect"),
]
run(tests,seeds)
