mutations=[
    ('format','close=93','close=92'),
    ('nan','return 4\n\treturn 1\n\n@export_abi\npub fn cli_eval_asserts','return 1\n\treturn 1\n\n@export_abi\npub fn cli_eval_asserts'),
    ('failure','failed: expected','failed: unexpected'),
    ('slot','b"#locale"','b"#localE"'),
    ('derive','b"@data_"','b"@Data_"'),
    ('finite','tag==0 and (s.read_u64_le(p+1)','tag==1 and (s.read_u64_le(p+1)'),
]
mutations += [
    ('range','n>=f64_from_bits(low)','n>f64_from_bits(low)'),
    ('snapshot','state[1]==0 or state[1]==3','state[1]==3'),
    ('permission','state[2+slot]!=1','state[2+slot]==1'),
    ('rollback','else: state[1]=3','else: state[1]=2'),
    ('turn','turns>=CLI_MAX_ASSERT_TURNS','turns>CLI_MAX_ASSERT_TURNS'),
    ('lifted','name[orig.len]==35','name[orig.len]!=35'),
    ('effects','b"performanceNow"','b"performanceNoW"'),
]
mutations += [
    ('segment','c==127','c==126'),
    ('typed','value<=9007199254740991','value<9007199254740991'),
    ('credit','count>CLI_MAX_STATIC_PAGES_PER_ROUTE','count>=CLI_MAX_STATIC_PAGES_PER_ROUTE'),
    ('claim','h[p+2]==owner','h[p+2]!=owner'),
    ('preview','if tag==1:', 'if tag==2:'),
    ('reader','tag!=4 and role<=2','tag!=4 and role<2'),
    ('message','b" -> "','b" <- "'),
]
mutations.append(('pageerror','a page of route','a Page of route'))
mutations += [
    ('page_transition','s[16+s[5]]=s[4]+1','s[16+s[5]]=s[4]'),
    ('page_refusal','s[10]=1','s[10]=0'),
    ('page_diagnostic','route-pages-eval','route-pages-evAl'),
]
mutations += [
    ('derive_cache','cells[index+1]=cells[0]','cells[index+1]=0'),
    ('operand','op==2 and pair','op==2 and not pair'),
    ('partial','op==6 and tag','op==6 and not tag'),
]
mutations += [
    ('turn_trap','code: tag+4,edit s:', 'code: tag+3,edit s:'),
    ('turn_binding','b"req_"','b"Req_"'),
    ('turn_error','precondition failed before','precondition failed after'),
]
mutations += [
    ('page_cursor','if s[7]>=s[6]: return 254','if false: return 254'),
    ('page_utf8','if not ce_valid(name) or not ce_valid(candidate): return 254','if false: return 254'),
]
# The auditor's m6b used equal-length canonical keys with a common prefix.
mutations.append(('claim_last_byte','for i in 0..<n:\n\t\t\t\tif h[p+4+i]', 'for i in 0..<n-1:\n\t\t\t\tif h[p+4+i]'))
mutations.append(('claim_first_byte','for i in 0..<n:\n\t\t\t\tif h[p+4+i]', 'for i in 1..<n:\n\t\t\t\tif h[p+4+i]'))
mutations += [
    ('query_member','query[owner.len]!=46','query[owner.len]!=47'),
    ('query_api','if mode==2:\n\t\tif query.len==owner.len','if mode==1:\n\t\tif query.len==owner.len'),
    ('refs_unique','b: row)==0: continue','b: row)==1: continue'),
    ('refs_tag','events[p]>2','events[p]>=2'),
]
mutations.append(('lower_select','if fields[at+3]==0:', 'if fields[at+3]!=0:'))
mutations += [
    ('payload_copy','dst[at+i]=src[row.start+i]', 'dst[at+i]=src[i]'),
    ('derive_order','if tags[i]==2:', 'if tags[i]==1:'),
]
mutations += [
    ('link_tie','cmp==0 and a>b','cmp==0 and a<b'),
    ('link_upper','upper and cmp==0','upper and cmp!=0'),
]
mutations += [
    ('list_offset','let start=p+5','let start=p+4'),
    ('lease_id','return id-1','return id'),
]
mutations += [
    ('scenario_dispatch','tag: op-1,index:,value: handle','tag: op,index:,value: handle'),
    ('scenario_id','if code==1: id=3','if code==1: id=2'),
]
mutations += [
    ('pure_failure','if not cli_pure_complete(edit entries:,scope:,index:,value: id,success:)','if not cli_pure_complete(edit entries:,scope:,index:,value: id,success: true)'),
    ('overlay_held','held[3]=cli_held_contract_text(overlays:,store: cx.contract_overlays,key: raw)','held[3]=CLI_ABSENT'),
    ('related_path','files[i+1]=related.at(i).file','files[i+1]=error.file'),
]
mutations += [('route_report','if kind==2: phase=2','if kind==2: phase=1')]
mutations += [
    ('span_column','location[1]=loc.line','location[1]=loc.col'),
    ('span_source','if loc.path!=4294967295:', 'if loc.path!=0 and loc.path!=4294967295:'),
    ('provided_by','dst[n]=component','dst[n]=0'),
    ('injected_by','if mode==1: return cli_injected_by(keys:,links:,key:,edit dst:)>=0','if mode==1: return cli_injected_by(keys:,links:,key:,edit dst:)==0'),
    ('injector_edge','dst[n]=link.component','dst[n]=link.key'),
]
mutations += [
    ('bare_owner','if mode==0 or query.len<=owner.len:', 'if query.len<=owner.len:'),
    ('separator','query[owner.len]!=46', 'query[owner.len]==47'),
    ('credit_wrap','as_u64(total)+as_u64(count)', 'as_u64(total+%count)'),
    ('sift','while i<n/2:\n\t\tvar j=', 'while i<(n-1)/2:\n\t\tvar j='),
    ('last_lease','id>state[3]', 'id>=state[3]'),
]
# Imported providers are mutated only in the isolated replay copy.
shared_mutations=[
    ('replacement_byte','provenance.lsrk','dst[n+2]=189','dst[n+2]=188'),
    ('trailing_component','provenance.lsrk','if part.start==part.end: break','if part.start==part.end: end=path.len'),
    ('prefix_length','workspace_policy.lsrk','if n!=b.end-b.start:', 'if n>b.end-b.start:'),
]
