"""Require a failing runtime observation in the selected replay for each change."""
from pathlib import Path
import os, subprocess, sys
g=Path(sys.argv[1])
def read(name): return (g/name).read_text()
from join_sources import join, prelude
from parity import test as run_test
prefix=prelude(g)
production=join(g,'join')
assert prefix+production==Path('pages.lsrk').read_text()
cases=[
    ('loan_epoch','if p[3]==4294967295: p[3]=0','if false: p[3]=0','private_epoch'),
    ('loan_extent','if pages>2147483647/width','if pages>=2147483647/width','extent'),
    ('loan_copy','if p[node]!=1: r.action=3','if false: r.action=3','loan_work'),
    ('owned_poison','state.poison=request.poison','state.poison=0','owned_poison'),
    ('rollover','if fresh==0: p[3]=4294967295','if false: p[3]=4294967295','private_rollover'),
    ('capacity_limit','if n>2147483647: return 4294967295','if n>2147483647: return 0','capacity_limit'),
    ('new_serial','if p[3]>=4294967295: return 0','if false: return 0','new_serial'),
    ('clone_poison','if p[3]>=4294967295 or p[a+4]!=0: return 0','if p[3]>=4294967295: return 0','clone_poison'),
    ('stream_cmp','if order>=2: return 2','if order>2: return 2','key_reply'),
    ('ticket_store','prior=key','prior=prior','key_stack'),
    ('ticket_column','row: ticket%64','row: ticket%63','key_position'),
    ('ticket_cmp','stored.integer<query.integer','stored.integer>query.integer','key_compare'),
    ('ticket_link','link: prior.word','link: 0','key_stack'),
    ('cell_bound','old>4 or next>4','old>4 or next>=4','cell_tags'),
    ('cell_type','next==0 or old==next','next==0 or old!=next','cell_tags'),
    ('address','b: (i>>24)&15','b: (i>>20)&15','cell_address'),
    ('root_leaf','if d==0 and node!=root: r.action=3','if false: r.action=3','root_leaf'),
    ('exhausted','if not present: return stop','if false: return stop','stream_policy'),
    ('retire_ticket','action: 2, id: as_u32(change.key)','action: 2, id: ticket','binding'),
    ('changed_address','as_u64(width)+as_u64(row)','as_u64(width)+0','changed_slot'),
    ('dead_hint','return offset<count','return offset<=count','dead_hint'),
    ('guard_alias','valid=start/32==hint/32','valid=true','hint_alias'),
    ('probe_init','if init.kind==3: return init','if false: return init','probe_init'),
    ('guard_open','slot: hint, key:, value:, pop: false','slot: hint, key:, value: 0, pop: false','cross_guard'),
    ('empty_decode','if n>src.len-4:', 'if n>=src.len-4:', 'empty_decode'),
    ('root_serial','if p[a+1]!=GC_PAGES_ROOT or p[a]!=(h>>32):','if p[a+1]!=GC_PAGES_ROOT:', 'root_reuse'),
    ('short_header','status: 1, at: src.len)','status: 1, at: 0)','partial_count'),
    ('short_word','m:, status: 1, at: src.len)','m:, status: 1, at: at)','partial_value'),
    ('stale_block','if a==0 or b==0 or left[a+6]','if a==0 and b==0 or left[a+6]','block_handles'),
    ('live_sibling','if p[top+2]==1:','if true:','block_siblings'),
    ('leaf_size','if size>128: return 64','if size>=128: return 64','blocks'),
    ('retain_leaf','if level==0 and child!=old: r.action=3','if level==0 and child!=old: r.action=1','blocks'),
    ('loan_charge','stack[52]=stack[52]+1','stack[52]=stack[52]+2','block_loan'),
    ('tail_shift','if dst.block!=tail/dst.width: kind=3','if dst.block==tail/dst.width: kind=3','block_loan'),
    ('trim_block','if p[node+2]!=0: break','if true: break','block_levels'),
    ('slot_order','command==1 and present: return 3','command==1 and present: return 4','typed_slots'),
    ('spelling','if previous: result.right=2','if previous: result.right=1','observation'),
    ('first_pair','if side==0 or held: return result','if side==0: return result','observation'),
    ('typed_range','tag: 8): plan.bound=1','tag: 9): plan.bound=1','typed_slots'),
    ('shared_stream','if state.unit==0: return 1','if state.unit!=0: return 1','typed_slots'),
    ('initializer','t.command=2\n\t\t\tt.poison=0','t.command=2\n\t\t\tt.poison=1','request_order'),
    ('relocate','if c==14 and present','if c==14 and not present','request_order'),
    ('select','if not keep:','if keep:','request_order'),
    ('schema','f.child=2+ordinal','f.child=1+ordinal','wire_order'),
    ('callback','if op==2 and cached','if op==3 and cached','wire_order'),
    ('wire','w.previous=1','w.previous=0','wire_order'),
    ('sparse','if a==b or pos==32','if pos==32','sparse_paths'),
    ('height','if pos==0: return node','if pos!=0: return node','cross_height'),
    ('reuse','valid=start/32==hint/32', 'valid=false', 'last_guard'),
    ('cursor','if start:', 'if true:', 'last_guard'),
    ('direction','p[node+4+2*n], slot: 1','p[node+4+2*n], slot: 0','order'),
    ('schedule','if cmp!=3: path[36]','if cmp==1: path[36]','order'),
    ('live','live[index]!=4294967296+generation','live[index]==4294967296+generation','transactions'),
    ('retain','if keep[i]==0','if keep[i]!=0','transactions'),
    ('shared','if shared and a==b','if false and a==b','sharing'),
    ('validation','id:): return i','id:): return declared.len','validation'),
    ('split','p[right+2]=17','p[right+2]=16','index_0'),
    ('copy','result.copies=copies','result.copies=0','index_1'),
    ('remove','p[a+2]=p[a+2]-1','p[a+2]=p[a+2]','index_3'),
    ('range','if mode==4 and found','if mode>=3 and found','index_0'),
    ('reserve','if need>gc_pages_room(p)','if need>=gc_pages_room(p)','retry'),
    ('release','p[2]=p[2]+1','p[2]=p[2]+2','index_0'),
    ('poison','if active: s.poison=1','if active: s.poison=0','control'),
    ('allocation','if state.fault==3: return 2','if state.fault==3: return 8','control'),
    ('comparison','if now[i]!=was[i]: return true','if now[i]!=was[i]: return false','control'),
    ('gap','if state.offset>=4','if state.offset>=3','stream_policy'),
    ('backward','hint-start)','hint-start+1)','stream_policy'),
    ('hint','valid=item.kind==1 and item.key==key','valid=item.kind==1','map_2'),
    ('guard','p[page+7+2*(hint&31)]=as_u64(value)','p[page+7+2*(hint&31)]=0','map_6'),
    ('probe','if s.command==3: reply=item.key==key','if s.command==3: reply=false','map_1'),
    ('digest','final_rounds: 3)','final_rounds: 2)','map_0'),
    ('cache','if cached and p[node+3]!=0','if false and p[node+3]!=0','map_1'),
    ('delta','if a.kind==b.kind and a.slot==b.slot','if a.kind==b.kind','map_2'),
    ('sort','return not previous or order==1','return not previous or order<=2','refusal'),
    ('truncated','if n>src.len-4','if n>src.len','refusal'),
    ('capacity','if count*%stride+4>','if count*%stride+4+1000>','map_0'),
]
vectors=Path('vectors.lsrk').read_text()
def select(s, root):
    return ''.join('pub fn test_gc_pages_'+part for part in s.split('pub fn test_gc_pages_')[1:] if part.startswith(root))
failures=[]
for name,old,new,test in cases:
    if test=='order': body=production+read('oracle/order.lsrk')
    elif test=='validation': body=read('registration.lsrk')
    elif test.startswith('index') or test=='retry':
        body=production+read('oracle/replay.lsrk')
    elif test.startswith('map'): body=production+read('oracle/map_replay.lsrk')
    else:
        body=production
        body+=select(read('oracle/edges.lsrk')+read('oracle/boundaries.lsrk'),test)
    assert old in body,(name,old)
    file=Path('seed_'+name+'.lsrk')
    file.write_text(prefix+body.replace(old,new)+select(vectors,test))
    try:
        run_test(file,test)
    except (AssertionError,ValueError) as e:
        failures.append(name)
        print('unexpected',name,str(e)[-900:],flush=True)
    else:
        print('refused',name,flush=True)
assert not failures,failures
