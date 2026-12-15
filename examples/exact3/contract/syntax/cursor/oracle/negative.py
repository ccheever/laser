"""A mutation is caught only if the intended K assertion fails."""
import os,subprocess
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
    ('pending_group','if child.status==CS_P_GROUPED: return child','if false: return child','cursor_decl_capacity'),
    ('call_retry','if n>plans.len or','if n>=plans.len or','cursor_call_order'),
]
for name,old,new,test in seeds:
    assert tests.count(old)==1,old
    source=tests.replace(old,new)
    if test in ['credit','hidden','reserved','crossing']:
        source=source.split('fn cs_verify_blocks(')[0]
    elif test!='green':
        source=source.split('fn cs_verify_tree(')[0]
    else:
        source=source.split('const CS_TREES_2:')[0]
    path=Path(f"change_{name}.lsrk")
    path.write_text(source)
    outcome=subprocess.run([os.environ['LASER'],'test',str(path)],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    path.with_suffix('.log').write_text(outcome.stdout)
    prefix='test_cs_cursor_' if test in ['credit','hidden','reserved'] else 'test_cs_cst_' if test=='crossing' else 'test_cs_'
    if outcome.returncode==0 or "FAIL "+prefix+test not in outcome.stdout:
        raise SystemExit(f"{name} survived or failed unexpectedly\n{outcome.stdout[-550:]}")
    print(name,"rejected",flush=True)
