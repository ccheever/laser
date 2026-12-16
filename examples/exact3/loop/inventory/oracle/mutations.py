"""One independent fault per test. Only clone the path from the fault to that test."""
import re
import json

faults=[
    ('relative','root.len==0','false','link_suffix'),
    ('relative','if n==1 and root[start]==46','if n==1 or root[start]==46','link_suffix'),
    ('relative','if n>target.len-at','if n>=target.len-at','link_suffix'),
    ('relative','if target[at]!=47','if false','link_errors'),
    ('resolve_link','if failed:','if false:','link_errors'),
    ('resolve_link','if cut>as_u64(target.len)','if cut>=as_u64(target.len)','link_suffix'),
    ('resolve_link','if base_validate(path)!=as_u64(path.len)','if false','link_errors'),
    ('walk','if cut>len','if cut!=len','dot_prefix'),
    ('walk','if s[4]==12: code=15','if false: code=15','walk_failures'),
    ('index','if cmp==0','if false','walk_duplicate'),
    ('selection', '+%amount', '-%amount', 'selection_retry'),
    ('selection', 'if next==6', 'if next==5', 'selection_read'),
    ('selection', 'if s[0]==36 and reply[2]==0', 'if s[0]==36 and reply[2]!=0', 'selection_retry'),
    ('selection', 's[0]==0 or action>2', 's[0]==0 and action>2', 'selection_errors'),
    ('selection', 'reply[2]!=0 and (s[0]!=36 or reply[2]!=1)', 'false', 'selection_errors'),
    ('build_drive', 'tag>1 or end==begin+1 or end==as_u32(s[24])', 'false', 'bad_directory'),
    ('build_reply', 'if s[0]==1', 'if false', 'bad_directory'),
    ('lossy', 'if next==0', 'if true', 'lossy_names'),
    ('lossy', 'written+=3', 'written+=2', 'lossy_names'),
    ('project', 'rows[j]>keys.len or rows[j+1]>keys.len-rows[j]', 'false', 'bad_key'),
    ('resolve', 'key[dep.len]>32', 'key[dep.len]>=32', 'dependency_prefix'),
    ('project', 'if choice==2', 'if choice==3', 'empty_word'),
    ('io', 'if stage==67:', 'if stage==68:', 'read_visitor'),
    ('io', 's[25]=3', 's[25]=2', 'read_visitor'),
    ('step','state[0]==0 or action>2','state[0]==0 and action>2','dead_step'),
    ('finish','if code!=0','if false','empty_repeats'),
    ('report','stage>14','false','report_bounds'),
    ('report','"reason"','"result"','report_events'),
    ('report','if debug:','if not debug:','report_events'),
    ('string','pos>b.len or b.len-pos<8','pos>b.len or b.len-pos<7','report_bounds'),
    ('utf8_message','bytes from index','byte from index','utf8_message'),
    ('locks','if s[16]==0','if s[16]!=0','empty_repeats'),
    ('listing','rows.len%2!=0 or base_validate(tree)','rows.len%2!=0 and base_validate(tree)','bad_lookup'),
    ('listing','if cmp<0','if cmp>0','sorted_listings'),
    ('store','if cmp==2 or cmp==0','if cmp==2','sorted_listings'),
    ('tally','if checked','if not checked','counter_modes'),
    ('page','start<=words.len','start<words.len','empty_page'),
    ('rank','if cmp==0','if cmp>0','sorted_inputs'),
    ('insert_input','key.len>text.len-used','key.len>=text.len-used','sorted_inputs'),
    ('find_input','words[1]>as_u64(text.len)','false','index_guards'),
    ('directories','s[39]!=2 or s[0]==0 or action>2 or r.len!=6','false','directory_reply'),
    ('directories','or r[1]>3','and r[1]>3','directory_reply'),
    ('directories','r[1]>3','r[1]>=3','directory_reply'),
    ('directories','if stage==79','if stage==78','directory_unwind'),
    ('directories','if stage==75 and r[1]==0','if stage==75 and r[1]!=0','directory_walk'),
    ('pending','if slots[slot]!=0: continue','if false: continue','pending'),
    ('pending','pos+as_u64(id.len)+1>','pos+as_u64(id.len)+1>=','pending'),
    ('pending','items[3*i+2]!=0','items[3*i+2]==0','pending'),
    ('batch_argv','--batch','--match','batch_command'),
    ('format_error','unknown variant ','unknown_variant ',169),
    ('format_error','unknown field ','unknown_field ',168),
    ('format_error','tag==3','tag==2',178),
    ('format_error','start:5','start:4',173),
    ('format_error','if end==0','if end!=0','format_error_guards'),
    ('io','input.read_u64_le(0)==2','input.read_u64_le(0)==1','cache_visitor'),
    ('index','if next==0: s[21]','if true: s[21]','walk_grow'),
    ('walk','s[6]>as_u64(b.len)','s[6]>=as_u64(b.len)','walk_grow'),
    ('check_links','if other==0: return','if other!=0: return','link_order'),
    ('snapshot_begin','if kind==1','if kind==2','clean'),
    ('sync','if stage==29','if stage==28','materialize'),
    ('sync','if stage==26:\n\t\tif r[2]!=0','if stage==26:\n\t\tif true','materialize'),
    ('lock_drive','s[6]>0xffffffff: return lo_inventory_finish(edit s:,code:3,start:0,size:0)\n\t\tif s[6]>as_u64(b.len): return lo_inventory_request(edit s:,op:1,stage:43','false: return lo_inventory_finish(edit s:,code:3,start:0,size:0)\n\t\tif s[6]>as_u64(b.len): return lo_inventory_request(edit s:,op:1,stage:43','lock_size'),
    ('lock_drive','s[6]>as_u64(b.len): return lo_inventory_request(edit s:,op:1,stage:43','s[6]>=as_u64(b.len): return lo_inventory_request(edit s:,op:1,stage:43','lock_size'),
    ('locks','if stage==43: return','if false: return','lock_size'),
    ('step','state[39]!=as_u64(operation) or state[0]==0','state[39]!=as_u64(operation) and state[0]==0','growth_error'),
    ('step','state[9]>as_u64(bytes.len)','state[9]>=as_u64(bytes.len)','cache_read'),
    ('step','reply[5]>as_u64(bytes.len)','reply[5]>=as_u64(bytes.len)','cache_read'),
    ('build_drive','s[6]>0xffffffff: return lo_inventory_finish(edit s:,code:3,start:0,size:0)\n\tif','s[6]>=0xffffffff: return lo_inventory_finish(edit s:,code:3,start:0,size:0)\n\tif','build_growth'),
    ('build_drive','s[6]>as_u64(b.len): return lo_inventory_request(edit s:,op:1,stage:53','s[6]>=as_u64(b.len): return lo_inventory_request(edit s:,op:1,stage:53','build_growth'),
    ('build_drive','s[6]>as_u64(b.len): return lo_inventory_request(edit s:,op:1,stage:53','false: return lo_inventory_request(edit s:,op:1,stage:53','build_growth'),
    ('build_reply','as_u64(b.len)<s[6]','as_u64(b.len)<=s[6]','build_growth'),
    ('push_file','if prev==0','if prev!=0',141),
    ('build_finish','cargo:rustc-env','cargo:rustc-end',141),
    ('find_lock','end<stop and','end<=stop and','final_lock'),
    ('lock_drive','if s[31]!=0: size','if false: size',120),
    ('locks','r[2]!=0 or s[6]>as_u64(b.len)','false','growth_error'),
    ('step','state[39]!=as_u64(operation) or state[0]==0 or action>2','false','growth_error'),
    ('cache_begin','s[6]>as_u64(b.len)','s[6]>=as_u64(b.len)','cache_exact'),
    ('io','as_u64(b.len)<s[6]','as_u64(b.len)<=s[6]','cache_exact'),
    ('io','stage==66','stage==65','cache_cleanup'),
    ('io','r[2]==2','r[2]==3','cache_read'),
    ('under','directory.len==0','directory.len==1',27),
    ('validate','end-start==2','end-start==3',5),
    ('input','Cargo.lock','Cargo.Lock',15),
    ('packages','ev[v+8]!=3','ev[v+8]!=2',104),
    ('packages','ev[name]!=14 or ev[version]!=14','ev[name]!=14 and ev[version]!=14',118),
    ('packages','pos>as_u64(keys.len)','pos>=as_u64(keys.len)','graph_capacity'),
    ('resolve','if found!=n: return n','if found==n: return n',87),
    ('project','if seen[i]==0: continue','if seen[i]!=0: continue',87),
    ('project','rows[rows[j+2]+k]>=n','false','bad_edge'),
    ('debug','x==9','x==8',115),
    ('find_lock','name.len>=10','name.len>=20',120),
    ('lock_drive','s[35]+=1','s[35]+=2',121),
    ('locks','s[28]=3','s[28]=0','failures'),
    ('quote','x==39','x==38','failures'),
    ('step','action==2','action==3','cancel'),
    ('digest','pos+8','pos+9','short_hash'),
    ('frame','at+8','at+7',126),
    ('implementation','manifest=false','manifest=true','missing_manifest'),
    ('path_less','a[i]==47','a[i]==46',141),
    ('content','+22>','+22>=','missing_manifest'),
    ('count','+%amount','-%amount',146),
    ('listing','return value','return 0',145),
    ('capture','slot:3','slot:4',144),
    ('store','count>=rows.len/2','count>rows.len/2','malformed_store'),
    ('store','base_validate(tree)!=as_u64(tree.len) or base_validate(listing)!=as_u64(listing.len)','false','malformed_store'),
    ('listing','not lo_inventory_fits(span:key,size:data.len) or not lo_inventory_fits(span:value,size:data.len)','false','malformed_store'),
    ('tree_entry','b"blob"','b"glob"',147),
    ('blob','end+1','end+2',156),
    ('stat','count==4 or count==5','true','stat_guard'),
    ('stat','result.len<2','false','stat_guard'),
    ('tracked','==47','==48','metadata'),
    ('snapshot','493','492','snapshot_actions'),
    ('cache','status==3','true','cache_io'),
    ('cache','result.len<6 or status>3','result.len<6 and status>3','cache_io'),
    ('cache','src[i]==10','src[i]==9',164),
    ('under','base_validate(path)!=as_u64(path.len) or base_validate(directory)!=as_u64(directory.len)','false','utf8'),
    ('under','base_validate(path)!=as_u64(path.len) or base_validate(directory)!=as_u64(directory.len)','base_validate(path)!=as_u64(path.len) and base_validate(directory)!=as_u64(directory.len)','utf8'),
]

def program(source,suite):
    pattern=r'^(?:pub )?fn (\w+)\(.*(?:\n(?:\t.*|//.*|$))*'
    funcs={m[1]:m[0] for m in re.finditer(pattern,source+'\n'+suite,re.M)}
    code=[source,suite]
    expected=set()
    for i,(entry,old,new,test) in enumerate(faults):
        name='lo_inventory_'+entry
        root='test_lo_inventory_'+str(test)
        assert old in funcs[name],(entry,old)
        sites={}
        def clone(key):
            body=funcs[key]
            if key==name: body=body.replace(old,new,1)
            else:
                for child in set(re.findall(r'\b(lo_inventory_\w+)\(',body))-{key}:
                    alias=clone(child)
                    body=body.replace(child+'(',alias+'(')
                if body==funcs[key]: return key
            alias=key+'_fault'+str(i)
            sites[key]=body.replace(key+'(',alias+'(')
            return alias
        testname=clone(root)
        assert testname!=root,(root,name)
        expected.add(testname)
        code+=sites.values()
    return '\n'.join(code)+'\n',expected

def check(source,suite,stage,laser,run):
    code,expected=program(source,suite)
    (stage/'mutants.lsrk').write_text(code)
    result=json.loads(run([laser,'test','mutants.lsrk','--json'],stage,True))
    assert len(result['entries'])==1 and result['entries'][0]['status']=='complete' and result['entry_errors']==0
    failed={r['test'] for r in result['failures']}
    assert expected==failed,(expected-failed,failed-expected)
    return dict(command='laser test mutants.lsrk --json',refused=len(failed),faults=faults)
