"""A mutation is caught only if the intended K assertion fails."""
import os,re,subprocess
from pathlib import Path

tests=Path('cursor_tests.lsrk').read_text()
seeds=[
    ('reserved','b"when\\x00if','b"wHen\\x00if','reserved'),
    ('mark','if raw<mark:','if raw<=mark:','credit'),
    ('capacity','if p.cst>=events.len/4:', 'if p.cst>=events.len/3:', 'credit'),
    ('discard','p.opt_seq=saved.opt_seq','p.opt_seq=saved.opt_seq+1','credit'),
    ('hidden','word: b"from"): break','word: b"form"): break','hidden'),
    ('order','return order[i+3]>order[j+3]','return order[i+3]<order[j+3]','crossing'),
    ('duplicate','order[prev+2]==kind: continue','order[prev+2]!=kind: continue','crossing'),
    ('overlap','or end>nodes[parent*9+2]: continue','or end>nodes[2]: continue','crossing'),
    ('address','pos<4: return CS_NONE','pos<5: return CS_NONE','crossing'),
    ('leaf','if kind==CS_UNIT: k=29','if kind==CS_UNIT: k=37','green'),
    ('unclosed','let opens=depth','let opens: u32=0','green'),
    ('balance','cs_cst_closed(src[hi-1])!=expected','cs_cst_closed(src[hi-1])==expected','green'),
    ('at','offset>nodes[id*9+4]','offset>=nodes[id*9+4]','green'),
    ('line_budget','if count>=lines.len/2: return false','if count+1>=lines.len/2: return false','digits'),
    ('digits','start+(span.end_col-1)','start+span.end_col','digits'),
    ('arity','if length and count!=1:', 'if length and count==1:', 'methods'),
    ('depth','if c==44 and depth==0:', 'if c==44 and depth!=0:', 'methods'),
    ('trailing','if comma!=CS_NONE and not multi: n=3','if comma==CS_NONE and not multi: n=3','methods'),
    ('edits','if edits.len<3*n:', 'if edits.len<=3*n:', 'methods'),
    ('empty','if end==CS_NONE: return CsResult(status: CS_TEXT_FULL, value: 0)', 'if end==CS_NONE: return CsResult(status: CS_TEXT_FULL, value: 1)', 'methods'),
    ('message','it is a literal','it is a symbol','hints'),
    ('section','id==6 or id==7:', 'id==6 or id==8:', 'hints'),
    ('stray','without a matching construct','without a matched construct','hints'),
    ('wrap','same+=1','same+=0','green'),
    ('slip','silent_reparent_on_slip: slip_ok','silent_reparent_on_slip: not slip_ok','green'),
    ('roundtrip','cst_roundtrip_exact: exact','cst_roundtrip_exact: not exact','green'),
    ('node_count','return nodes[id*9+7]-id','return nodes[id*9+7]-id+1','green'),
    ('token_count','return nodes[id*9+2]-nodes[id*9+1]','return nodes[id*9+2]-nodes[id*9+1]+1','green'),
    ('legacy','return CS_P_BRACE','return CS_P_NEWLINE','blocks'),
    ('required','if required and frame[1]==0:', 'if required and frame[1]==1:', 'blocks'),
    ('slashdash','mark: frame[3], kind: 8','mark: frame[3], kind: 7','blocks'),
    ('list','items[count]=item.value','items[count]=item.value+1','blocks'),
    ('suppress','if line==rows[j*3]:','if line!=rows[j*3]:','errors'),
    ('sort','return rows[i]<rows[j]','return rows[i]>rows[j]','errors'),
    ('budget','n=CS_MAX_REFUSALS','n=CS_MAX_REFUSALS-1','errors'),
    ('retired','and not retired and n>CS_MAX_REFUSALS','and n>CS_MAX_REFUSALS','errors'),
    ('path','ext: b".contract"','ext: b".contractx"','uses'),
    ('import','ext: b".mjs"','ext: b".mjsx"','uses'),
    ('alias','alias=local.value','alias=name.value','uses'),
    ('retry','p.pos=head.value','p.pos=head.value+1','uses'),
    ('timer','if id<4:', 'if id<2:', 'names'),
    ('gate','if gate!=CS_NONE:', 'if gate==CS_NONE:', 'names'),
    ('default_ms','fallback: b"1000"', 'fallback: b"100"', 'names'),
    ('typename','if form.len==7 and','if form.len==8 and','names'),
    ('printed_type','single: false, json: false, edit dst: dst.tail_mut(pos)', 'single: false, json: true, edit dst: dst.tail_mut(pos)', 'names'),
    ('persist','a derive is recomputed','a derive is transformed','names'),
    ('platform','p.pos=p.pos+4','p.pos=p.pos+3','names'),
    ('continue','above, and a declaration','above, and each declaration','names'),
    ('same_line','parentheses opened there','parentheses nearby','names'),
    ('option_case','if option_case and cs_p_case_value','if not option_case and cs_p_case_value','expected'),
    ('unit_text','at=cs_p_unit_text(id: t.unit_id','at=cs_p_unit_text(id: 1','expected'),
    ('newline','an action prop is declared','an action is declared','expected'),
    ('binder','expected a name, found','expected a symbol, found','expected'),
    ('duplicate_attr','ranges[j*2+1]-at==width','ranges[j*2+1]-at!=width','dups'),
    ('duplicate_location','first declared at','also declared at','dups'),
    ('decl_skip','if p.pos==start:', 'if p.pos!=start:', 'declarations'),
    ('decl_limit','not p.recover or n>=CS_MAX_REFUSALS','not p.recover or n>CS_MAX_REFUSALS','declarations'),
    ('decl_restore','if disabled:\n    let restored=cs_p_discard_end(edit p:, saved:)\n  if child.status', 'if not disabled:\n    let restored=cs_p_discard_end(edit p:, saved:)\n  if child.status', 'cursor_decl_capacity'),
    ('decl_mark','mark: raw, kind: 8','mark: raw, kind: 7','declarations'),
    ('timeline','idx: prior[i]+1','idx: prior[i]','declarations'),
    ('legacy_shape','shape Name','shape Identifier','declarations'),
    ('import_message','only a \\x60.contract','only the \\x60.contract','declarations'),
    ('route_duplicate','start==p.pos and has_routes','start!=p.pos and has_routes','cursor_decl_capacity'),
    ('arg_depth','if p.last>frame[1]:','if p.last<frame[1]:','args'),
    ('arg_key','for i in 0..<words:\n    if i!=0:', 'for i in 0..<words:\n    if i!=1:', 'args'),
    ('arg_value','cells[1]=as_u64(value)', 'cells[1]=as_u64(span)', 'args'),
    ('arg_colon','named arguments use','named arguments prefer','args'),
    ('arg_comma','items[frame[0]]=arg','items[frame[0]]=0','args'),
    ('after_else','fn cs_p_after_else(edit p: CsParser, tokens: Slice[u32]) -> CsResult:\n  return cs_p_newline(edit p:, tokens:)', 'fn cs_p_after_else(edit p: CsParser, tokens: Slice[u32]) -> CsResult:\n  return CsResult(status: CS_OK, value: p.pos)', 'after_else'),
    ('margin_column','at.end_col=width+1','at.end_col=width','margins'),
    ('margin_break','dst[pos]=10\n      pos+=1','dst[pos]=13\n      pos+=1','margins'),
    ('margin_fit','if pos==CS_NONE: return CsResult(status: CS_TEXT_FULL, value: 0)','if pos==CS_NONE: return CsResult(status: CS_TEXT_FULL, value: 1)','margins'),
    ('margin_utf8','src[i]>=192','src[i]>=128','cursor_invalid_margin'),
    ('retired_when','replacement.len==2 and','replacement.len==3 and','retired'),
    ('retired_edit','edits[i+2]=replacement_id','edits[i+2]=token','retired'),
    ('retired_budget','p.edits>=edits.len/3','p.edits>edits.len/3','retired'),
    ('hidden_free','known or cs_p_name_present','known and cs_p_name_present','resolve'),
    ('deferred','host or calls[j+2]!=0','host and calls[j+2]!=0','resolve'),
    ('shadow','plans[i]=CS_CALL_SHADOW','plans[i]=CS_CALL_FORM','resolve'),
    ('length_property','if name.len!=6 or','if name.len!=5 or','resolve'),
    ('call_edits','order[written]=k','order[written]=k+1','resolve'),
    ('order_tie','  return a<b\n\nfn cs_p_sink','  return a>b\n\nfn cs_p_sink','cursor_file_order'),
    ('order_col','return rows[i+1]<rows[j+1]','return rows[i+1]>rows[j+1]','cursor_file_order'),
    ('order_empty','arrange: lexed!=0','arrange: true','cursor_file_order'),
    ('property_files','components==0 or properties==0','components==0 and properties==0','cursor_properties'),
    ('property_msg','src: b"a property lives in the test','src: b"a property lives in a test','cursor_properties'),
    ('css_hint',"CSS's declaration; a line","CSS's rule; a line",'literals'),
    ('css_quote','quote: true, at: n, edit dst:', 'quote: false, at: n, edit dst:', 'literals'),
    ('attr_token','p.pos=id+2','p.pos=id+1','literals'),
    ('attr_name','name.len==17 and cs_matches','name.len==16 and cs_matches','literals'),
    ('attr_form','tag==0 or tag==1 or tag==3','tag==0 or tag==1 or tag==4','literals'),
    ('attr_extent','attrs[i+2]=p.pos','attrs[i+2]=head','literals'),
    ('unit_col','next.span.col!=at.end_col','next.span.col==at.end_col','literals'),
    ('attr_unit','a bare number is pixels','a bare number is points','literals'),
    ('attr_row_fit','if index>=attrs.len/3:', 'if index+1>=attrs.len/3:', 'cursor_literal_loans'),
    ('attr_row_value','attrs[i+1]=value','attrs[i+1]=head','cursor_literal_loans'),
    ('attr_unit_line','next.span.line!=at.line','next.span.line==at.line','cursor_literal_loans'),
    ('attr_unit_msg','if n==CS_NONE: return full\n  error.line=at.line','if n==CS_NONE: return ok\n  error.line=at.line','cursor_literal_loans'),
    ('sig_bare','params[2*count+1]=CS_NONE','params[2*count+1]=type_id','signatures'),
    ('sig_type','params[2*count+1]=type_id','params[2*count+1]=request.value','signatures'),
    ('sig_duplicate','word: key):\n      return CsResult(status: CS_SIG_REPEATED','word: b"never"):\n      return CsResult(status: CS_SIG_REPEATED','signatures'),
    ('sig_limit','if count>=params.len/2:', 'if count+1>=params.len/2:', 'signatures'),
    ('sig_function','function parameter','function argument','signatures'),
    ('sig_legacy','legacy \\x60: ReturnType','legacy \\x60: ResultType','signatures'),
    ('sig_writes','effects are inferred','effects are explicit','signatures'),
    ('sig_body','p.pos=p.pos+2\n    return CsResult(status: CS_SIG_BLOCK','p.pos=p.pos+1\n    return CsResult(status: CS_SIG_BLOCK','signatures'),
    ('sig_empty','body after \\x60:\\x60 needs','body after \\x60:\\x60 requires','signatures'),
    ('pending_group','if child.status==CS_P_GROUPED: return child','if false: return child','cursor_decl_capacity'),
    ('node_depth','p.view_depth>=256','p.view_depth>256','nodes'),
    ('node_next','value: depth+1','value: depth','nodes'),
    ('node_state','word: b":") and cs_p_peek2','word: b"=") and cs_p_peek2','nodes'),
    ('node_method','word: b"forEach"','word: b"foreach"','nodes'),
    ('node_map','return CS_NODE_MAP','return CS_NODE_METHOD','nodes'),
    ('node_provide','for the value of that name','for its value','nodes'),
    ('node_attribute','deeper than the element','below the element','nodes'),
    ('node_stray','a matching construct','a matching block','nodes'),
    ('node_upper','ch>=65 and ch<=90','ch>65 and ch<=90','nodes'),
    ('node_last','ch>=65 and ch<=90','ch>=65 and ch<90','nodes'),
    ('node_children','value: p.pos)\n    let bytes=cs_p_newline_message','value: 1)\n    let bytes=cs_p_newline_message','nodes'),
    ('node_legacy','return CS_NODE_EACH','return CS_NODE_FOR','nodes'),
    ('node_window','if count<4 and tokens','if count<3 and tokens','cursor_node_loans'),
    ('node_text','or t.text.end>text.len: return invalid','or t.text.end>=text.len: return invalid','cursor_node_loans'),
    ('node_order','or t.text.start>t.text.end or','or t.text.start<t.text.end or','cursor_node_loans'),
    ('node_loan','if bytes==CS_NONE: return invalid\n    return CsResult(status: CS_NODE_NEWLINE','if false: return invalid\n    return CsResult(status: CS_NODE_NEWLINE','cursor_node_loans'),
    ('stmt_depth','if p.stmt_depth>=64: return CsResult(status: CS_ST_DEPTH, value: p.pos)','if p.stmt_depth>64: return CsResult(status: CS_ST_DEPTH, value: p.pos)','statements'),
    ('stmt_depth_end','p.stmt_depth=p.stmt_depth-1','p.stmt_depth=p.stmt_depth+1','statements'),
    ('stmt_send','return CS_ST_SEND','return CS_ST_LET','statements'),
    ('stmt_more','return CS_ST_MORE','return CS_ST_REFRESH','statements'),
    ('stmt_retry','return CS_ST_RETRY','return CS_ST_MORE','statements'),
    ('stmt_bare','a name alone is not a statement','a name alone is a statement','statements'),
    ('stmt_suffix','text[i]==45: return true','text[i]==46: return true','statements'),
    ('stmt_target','status: verb, value: target.value','status: verb, value: 0','statements'),
    ('stmt_expected','more resource','more item','statements'),
    ('stmt_name','if suffix.status!=0: return CsResult(status: CS_ST_NAME','if suffix.status!=0: return CsResult(status: CS_ST_EXPECTED','statements'),
    ('stmt_write','if collection: return CsResult(status: CS_ST_WRITE','if false: return CsResult(status: CS_ST_WRITE','cursor_stmt_frames'),
    ('stmt_frame','if p.stmt_depth==0: return CsResult','if false: return CsResult','cursor_stmt_frames'),
    ('stmt_open','fn cs_p_stmt_send(edit p: CsParser, tokens: Slice[u32], text: Slice[u8]) -> CsResult:\n  if not cs_p_eat_punct(edit p:, tokens:, text:, word: b"("):\n    return CsResult(status: CS_ST_OPEN, value: p.pos)\n','fn cs_p_stmt_send(edit p: CsParser, tokens: Slice[u32], text: Slice[u8]) -> CsResult:\n  if not cs_p_eat_punct(edit p:, tokens:, text:, word: b"("):\n    return CsResult(status: CS_ST_EQUAL, value: p.pos)\n','cursor_stmt_frames'),
    ('window_limit','if state.len<4: return invalid','if state.len<=4: return invalid','cursor_stmt_window'),
    ('window_tag','if tag>CS_ST_MATCH and tag!=CS_ST_WRITE:', 'if tag>=CS_ST_MATCH and tag!=CS_ST_WRITE:', 'statements'),
    ('window_head','state[0]=p.pos\n  state[1]=r.value','state[0]=p.pos+1\n  state[1]=r.value','statements'),
    ('window_target','state[3]=r.value','state[3]=0','statements'),
    ('window_send','state[3]=1\n  return CsResult','state[3]=0\n  return CsResult','statements'),
    ('window_name','r.status==CS_ST_COMMAND and p.pos==4','r.status==CS_ST_COMMAND and p.pos==3','statements'),
    ('window_failed','if failed: child.status=1','if failed: child.status=0','statements'),
    ('window_closer','state[0]=p.pos-previous','state[0]=p.pos','statements'),
    ('window_depth','or depth==0 or depth>64','or depth==0 or depth>=64','cursor_stmt_window'),
    ('window_size','if count<limit and tokens','if count>limit and tokens','cursor_stmt_window'),
    ('call_retry','if n>plans.len or','if n>=plans.len or','cursor_call_order'),    ('branch_store', 'arms[i+2]=body', 'arms[i+2]=condition', 'branches'),
    ('branch_condition', 'arms[i+1]=condition', 'arms[i+1]=head', 'branches'),
    ('branch_short', 'count>=arms.len/3', 'count>arms.len/3', 'cursor_branch_frames'),
    ('branch_cell', 'cells.len<4: return CsResult(status: CS_TOKEN_FULL, value: index)', 'cells.len<3: return CsResult(status: CS_TOKEN_FULL, value: index)', 'cursor_branch_frames'),
    ('branch_guard', 'if first and cs_p_peek_past_newlines_slashdash_word', 'if cs_p_peek_past_newlines_slashdash_word', 'branches'),
    ('branch_elif', 'status: CS_IF_ELIF, value: head', 'status: CS_IF_ELIF, value: head+1', 'branches'),
    ('branch_depth', 'p.stmt_depth=p.stmt_depth+1\n    return CsResult(status: CS_IF_ELIF', 'p.stmt_depth=p.stmt_depth+0\n    return CsResult(status: CS_IF_ELIF', 'branches'),
    ('branch_when', 'if first and cs_p_at_ident', 'if cs_p_at_ident', 'branches'),
    ('branch_skip', 'mark: row.raw_idx, kind: 8', 'mark: row.raw_idx, kind: 3', 'branches'),
    ('branch_brace', 'status: CS_IF_BRACE, value: p.pos', 'status: CS_IF_BRACE, value: at', 'branches'),
    ('branch_empty', 'if disabled: return CsResult(status: CS_IF_EMPTY_SKIP', 'if false: return CsResult(status: CS_IF_EMPTY_SKIP', 'branches'),
    ('branch_tail', 'cells[2]=as_u64(otherwise)', 'cells[2]=as_u64(span)', 'branches'),
    ('branch_restore', 'p.stmt_depth=entered', 'p.stmt_depth=entered+1', 'branches'),
    ('branch_abort', 'let restored=cs_p_discard_end(edit p:, saved:)\n  if child.status!=0', 'let restored=true\n  if child.status!=0', 'cursor_branch_frames'),
    ('branch_old', 'else if\\x60 was retired', 'else If\\x60 was retired', 'branches'),
    ('match_init', 'if slots.len<3: return false\n  slots[0]=CS_NONE', 'if slots.len<=3: return false\n  slots[0]=CS_NONE', 'cursor_match_frames'),
    ('match_slot', 'slots[1]=body', 'slots[1]=body+1', 'matches'),
    ('match_bind', 'slots[0]=arm.value', 'slots[0]=0', 'matches'),
    ('match_absent', 'slots[2]=body', 'slots[2]=CS_NONE', 'matches'),
    ('match_dups', 'status: CS_M_DUP_SOME, value: start', 'status: CS_M_DUP_SOME, value: p.pos', 'matches'),
    ('match_dupn', 'status: CS_M_DUP_NONE, value: start', 'status: CS_M_DUP_NONE, value: p.pos', 'matches'),
    ('match_enum', 'if multi: return CsResult(status: CS_M_PATTERN', 'if false: return CsResult(status: CS_M_PATTERN', 'matches'),
    ('match_case', 'if count==0: return CsResult(status: CS_M_NEED_CASE', 'if false: return CsResult(status: CS_M_NEED_CASE', 'matches'),
    ('match_close', 'name.status!=0: return CsResult(status: CS_ST_NAME', 'false: return CsResult(status: CS_ST_NAME', 'matches'),
    ('match_word', 'id: r.value, option_case: true, edit dst:)', 'id: r.value, option_case: false, edit dst:)', 'matches'),
    ('match_retired', 'CS_M_BRACE_SOME+(arm.status-CS_M_SOME)', 'CS_M_BRACE_SOME+(arm.status-CS_M_SOME)+1', 'matches'),
    ('match_payload', 'payload[0]=as_u64(pattern)', 'payload[0]=as_u64(body)', 'matches'),
    ('match_items', 'payload[1]=as_u64(body)', 'payload[1]=as_u64(span)', 'matches'),
    ('match_tail', 'cells[2]=as_u64(selected)', 'cells[2]=as_u64(subject)', 'cursor_match_frames'),
    ('match_normal', 'cells[2]=as_u64(none)', 'cells[2]=as_u64(selected)', 'cursor_match_frames'),
    ('match_none', 'cells[1]=as_u64(CS_NONE)', 'cells[1]=as_u64(selected)', 'cursor_match_frames'),

]
# Keep the intended test family and the transitive closure of its
# declarations. The positive run exercises every test in the full join.
# Mutation still has to fail that exact family on the three-arm runner.
def declarations(code):
    heads=list(re.finditer(r"(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|record|sum|const) (\w+)",code))
    units={}
    for i,head in enumerate(heads):
        assert head[1] not in units
        stop=heads[i+1].start() if i+1<len(heads) else len(code)
        units[head[1]]=code[head.start():stop]
    return units

def family(prefix):
    todo=[n for n in units if n.startswith(prefix)]
    assert todo,prefix
    keep=set()
    while todo:
        name=todo.pop()
        if name in keep: continue
        keep.add(name)
        todo.extend(dependencies[name]-keep)
    return ''.join(body for name,body in units.items() if name in keep)

units=declarations(tests)
dependencies={}
for symbol,body in units.items():
    code=re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*','',body)
    dependencies[symbol]=set(re.findall(r'\b\w+\b',code)) & units.keys()

assert len(set(x[0] for x in seeds))==len(seeds)
for name,old,new,test in seeds:
    prefix='test_cs_cursor_' if test in ['credit','hidden','reserved'] else 'test_cs_cst_' if test=='crossing' else 'test_cs_'
    assert tests.count(old)==1,old
    source=family(prefix+test)
    assert source.count(old)==1,(name,old)
    source=source.replace(old,new)
    path=Path(f"change_{name}.lsrk")
    path.write_text(source)
    outcome=subprocess.run([os.environ['LASER'],'test',str(path)],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    path.with_suffix('.log').write_text(outcome.stdout)
    if outcome.returncode==0 or "FAIL "+prefix+test not in outcome.stdout:
        raise SystemExit(f"{name} survived or failed unexpectedly\n{outcome.stdout[-550:]}")
    print(name,"rejected",flush=True)
