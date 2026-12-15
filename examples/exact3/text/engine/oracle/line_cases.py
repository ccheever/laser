"""Build standalone UAX 14 replays without changing the production K."""
from assemble import here, scratch


def cases(source, counts, literal, corpus=False):
    tests = source + "\n" + (here / "oracle/linebreak.lsrk").read_text()
    name = "line_corpus" if corpus else "line"
    data = (scratch / (name + ".bin")).read_bytes()
    tests += ('\n@export_abi\nfn test_te_line_vectors() -> bool:\n\tfacets no_gc, fuel\n'
              f'\treturn te_replay_lines(data: {literal(data)}, count: {counts[name]})\n')
    if not corpus:
        data = (scratch / "ascii.bin").read_bytes()
        tests += ('\n@export_abi\nfn test_te_ascii() -> bool:\n\tfacets no_gc, fuel\n'
                  f'\treturn te_replay_ascii(data: {literal(data)})\n')
        data = (scratch / "tokens.bin").read_bytes()
        tests += ('\n@export_abi\nfn test_te_tokens() -> bool:\n\tfacets no_gc, fuel\n'
                  f'\treturn te_replay_tokens(data: {literal(data)}, count: {counts["tokens"]})\n')
    return tests


def mutations():
    return [
        ("token_short", "cursor.count-first>=dst.len/2", "cursor.count-first>=dst.len"),
        ("token_invalid", "cursor.byte==0 and base_validate(text)!=", "cursor.byte==0 and base_validate(text)=="),
        ("line_short", "if window.done==0: return -2", "if window.done==0: return 0"),
        ("token_merge", "last.zwj_end=token.zwj_end", "last.zwj_end=0"),
        ("token_gather", "var parts: u32=1", "var parts: u32=0"),
        ("token_request", "cursor.phase==1 and tt_line_break_class(cp)==TT_LB_CJ",
         "cursor.phase==1 and tt_line_break_class(cp)==TT_LB_ID"),
        ("mandatory", "cls==TT_LB_BK or", "cls==TT_LB_AL or"),
        ("line_crlf", "if a==TT_LB_CR and b==TT_LB_LF: return false",
         "if a==TT_LB_CR and b==TT_LB_LF: return true"),
        ("numeric", "and after.cls==TT_LB_NU", "and after.cls==TT_LB_AL"),
        ("pairing", "state.ri_odd!=0 and b==TT_LB_RI", "state.ri_odd==0 and b==TT_LB_RI"),
        ("quote", "prefix and te_lb_initial(token.cp)", "prefix and te_lb_final(token.cp)"),
        ("lookahead", "at: p+5)", "at: p+2)"),
        ("line_end", "if end: dst[p]=text.len", "if end: dst[p]=0"),
        ("line_capacity","if dst.len-p<stride: return -2", "if dst.len-p<stride: return -1"),
        ("strict", "if strict: cls=TT_LB_NS", "if strict: cls=TT_LB_AL"),
        ("forced", "te_flag(te_mandatory(initial.last_cls))", "te_flag(not te_mandatory(initial.last_cls))"),
        ("resume_before", "before_cp: b.cp, before_cls: b.cls", "before_cp: b.cp, before_cls: a.cls"),
    ]
