"""Publish the joined parser operations for independent K consumers."""
from pathlib import Path
import shutil
import sys

from production import module, shared, syntax

out = Path(sys.argv[1]).resolve()
body = syntax(out, ("lex", "tree", "members", "walk", "cursor", "expr", "decl", "view", "steps"))
body += (shared/"attribute.lsrk").read_text()
module(out/"parser.lsrk", body, {
    "CsResult", "CsSpan", "CsParser", "CsLexResult", "cs_lex",
    "cs_span_at", "cs_span_point", "cs_span_token", "cs_span_hash",
    "cs_span_fmt", "cs_span_debug_fmt", "cs_span_eq", "cs_span_cmp",
    "cs_p_decl_loan", "cs_decl_step", "cs_decl_parse", "cs_decl_query",
    "cs_view_step", "cs_view_packed_step", "cs_view_capacity", "cs_steps_parse",
    "cs_p_boot", "cs_p_body_step", "cs_p_side_frame", "cs_p_discard_begin",
    "cs_p_discard_end", "cs_p_block_open", "cs_p_block_next",
    "cs_p_block_resume", "cs_p_block_close", "cs_p_statement",
    "cs_p_statement_close", "cs_p_action", "cs_p_action_line",
    "cs_p_source_text", "cs_p_method_plan", "cs_p_call_plans",
    "cs_p_expr_effects", "cs_p_method_error", "cs_p_decl_head",
    "cs_p_decl_result", "cs_p_attr_value", "cs_ex_parse", "cs_p_attr_fold", "cs_p_attr_unit",
})
for name in ("children.lsrk", "pending.lsrk"):
    shutil.copyfile(shared/name, out/name)
