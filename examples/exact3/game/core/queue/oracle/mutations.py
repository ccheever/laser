"""One injected implementation per law, sharing the unchanged test inputs."""
import os
from pathlib import Path
import re
import subprocess

source=Path('tests.lsrk').read_text()
production=Path('queue.lsrk').read_text()
names={}
for m in re.finditer(r'^(?:pub )?fn (\w+)\(.*\n(?:\t.*\n)*',source,re.M):
    names[m[1]]=m[0]
faults=[
    ('gc_queue_insert','for i in 0..<at','for i in 1..<at','dirty_tables'),
    ('gc_queue_frame_fits','size!=0 and ','','typed_loan'),
    ('gc_queue_stamp','player: 0','player: 1','typed_loan'),
    ('gc_queue_capsule_topic','tag: 5','tag: 4','typed_loan'),
    ('gc_queue_pointer','tag==3','tag==2','typed_loan'),
    ('gc_queue_pinned_charge','+size','+0','typed_loan'),
    ('gc_queue_press_note','count>=256','count>256','typed_press'),
    ('gc_queue_press_limit','count>=256','count>256','typed_press'),
    ('gc_queue_name_part','left.eq_at(0, right)','true','typed_press'),
    ('gc_queue_search','count-1','count','search'),
    ('gc_queue_reply','tick<=at','tick<at','search'),
    ('gc_queue_frame_loan','size>=4294967295','size>4294967295','loan_limit'),
    ('gc_queue_new_guard','detached: false','detached: true','guard_state'),
    ('gc_queue_publish','before>queued','false','short_tables'),
    ('gc_queue_finish','return GC_QUEUE_DECODE','return 0','precedence'),
    ('gc_queue_content','registered:,','registered: true,','precedence'),
    ('gc_sim_record_inputs','spent+1','spent','guard'),
    ('gc_input_recording_is_attached','not detached','detached','guard'),
    ('gc_input_recording_detach','action=GC_QUEUE_PARK','action=GC_QUEUE_STAY','guard'),
    ('gc_input_recording_attach','if active:', 'if not active:', 'guard'),
    ('gc_input_recording_drop','if detached:', 'if not detached:', 'guard'),
    ('gc_queue_may_restore','current==saved','current!=saved','guard'),
    ('gc_sim_check_capsule_inputs','state==1','state==0','policy'),
    ('gc_sim_check_capsule_inputs','r.pos!=pending.len','r.pos==pending.len','reserved_suffix'),
    ('gc_sim_check_capsule_inputs','slots: true','slots: false','reserved_contact'),
    ('gc_sim_record_capsule_inputs','lease.capsule=true','lease.capsule=false','lease_bounds'),
    ('gc_queue_begin','live.next_generation=lease.generation','live.next_generation=0','guard_state'),
    ('gc_queue_park','live.active=false','live.active=true','guard_state'),
    ('gc_queue_resume','live.generation=lease.generation','live.generation=0','guard_state'),
    ('gc_queue_stop','live.active=false','live.active=true','guard_state'),
    ('gc_queue_reserve','required>4294967295','required>=4294967295','no_space'),
    ('gc_queue_trace','next.used>log.len','next.used>=log.len','no_space'),
    ('gc_sim_inputs_queued','id==since','id!=since','partial_release'),
    ('gc_sim_input_cursor','return v.cursor','return 0','trace_0'),
    ('gc_sim_input_log_usage','since: 0','since: 1','trace_0'),
    ('gc_sim_release_inputs','through>=confirmed','through>confirmed','trace_0'),
    ('gc_queue_retain','>=from_tick','>from_tick','partial_release'),
    ('gc_queue_retain','log.len-p<20','log.len-p<=20','empty_payload'),
    ('gc_queue_request','<now','<=now','policy'),
    ('gc_queue_request','active and capsule','active or capsule','policy'),
    ('gc_sim_input','if limit==1','if limit==2','press_limit'),
    ('gc_queue_finish','if accept_any','if not accept_any','framing'),
    ('gc_queue_content','registered:,','registered: false,','framing'),
    ('gc_sim_send','capacity: dst.len','capacity: dst.len-1','framing'),
    ('gc_sim_send','src: payload, text: false','src: payload, text: true','binary_frames'),
    ('gc_sim_set_args','text: false','text: true','binary_frames'),
    ('gc_sim_set_args','capacity: dst.len','capacity: dst.len-1','framing'),
    ('gc_queue_consume','event.tail(9), slots: true','event.tail(9), slots: false','anchors'),
    ('gc_queue_consume','held.tail(9), slots: true','held.tail(9), slots: false','anchors'),
    ('gc_queue_consume','b==GC_EVENTS_BAD: return false','b==GC_EVENTS_BAD: return true','anchors'),
    ('gc_queue_consume','if b==8:','if false:','anchors'),
    ('gc_queue_args_request','if keep_given','if not keep_given','publish'),
    ('gc_queue_frame_size','args+4','args+3','frame_sizes'),
    ('gc_queue_reuse','seed==6','seed!=6','publish'),
    ('gc_queue_skip_release','seed==4','seed!=4','publish'),
    ('gc_queue_effects','active or seed==1','active and seed==1','publish'),
    ('gc_queue_insert','handles[at]=count','handles[at]=at','publish'),
    ('gc_queue_page','page.first=20','page.first=19','pages'),
    ('gc_queue_page','log.len<20','log.len<=20','page_bounds'),
    ('gc_queue_page','log.len<20 or log.read_u32_le(16)!=log.len-20','false','page_bounds'),
    ('gc_queue_trim','inclusive and through','inclusive or through','page_bounds'),
    ('gc_queue_end','remaining==0','remaining!=0','pages'),
    ('gc_queue_trim','minimum+=1','minimum+=0','pages'),
    ('gc_queue_charge','total+row.bytes','total+row.bytes+1','pages'),
    ('gc_queue_position','tick:)','tick: tick+1)','routes'),
    ('gc_queue_pause','ticks[i]>now','ticks[i]>=now','routes'),
    ('gc_sim_is_paused','fault==7','fault==6','routes'),
    ('gc_sim_inject_input_fault','fault==2','fault==3','routes'),
]
# Pick a real held-move admission with a consumed row.
import struct
for i,line in enumerate(Path('admissions.txt').read_text().splitlines()):
    data=bytes.fromhex(line)
    pos=25
    def field():
        global pos
        size=struct.unpack_from('<I',data,pos)[0]
        pos+=4
        value=data[pos:pos+size]
        pos+=size
        return value
    event,b,q,held,log=(field() for _ in range(5))
    pos+=6
    next_pending=field()
    if len(field())<len(held):
        faults.append(('gc_queue_consume','slot:, old_slot:,','slot: 77, old_slot:,',f'admission_{i}'))
        break
else: raise ValueError('no consumption frame')
# Duplicate only the path between the changed declaration and the test.
def mutant(index,fn,old,new,test):
    assert names[fn] in production and names[fn].count(old)==1,(fn,old)
    rename={}
    result=[]
    def visit(name):
        code=names[name]
        if name!=fn:
            for dep in re.findall(r'\b(\w+)\(',code.split('\n',1)[1]):
                if dep in names and dep not in rename: visit(dep)
            if not any(re.search(rf'\b{k}\(',code) for k in rename): return
        else:
            code=code.replace(old,new)
        rename[name]=f'gc_queue_mut{index}_{name}'
        if name==test: rename[name]=f'test_gc_queue_mut{index}_{fn}'
        result.append(re.sub(r'\b\w+\b',lambda m:rename.get(m[0],m[0]),code))
    visit(test)
    return ''.join(result),rename[test]

joined=[source]
expected=[]
for index,(fn,old,new,suffix) in enumerate(faults):
    body,case=mutant(index,fn,old,new,'test_gc_queue_'+suffix)
    joined.append(body)
    expected.append(case)
Path('faults.lsrk').write_text('\n'.join(joined))
r=subprocess.run([os.environ['LASER'],'test','faults.lsrk'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
Path('faults.log').write_text(r.stdout)
actual=set(re.findall(r'FAIL (test_gc_\w+)',r.stdout))
if r.returncode==0 or set(expected)!=actual:
    print(r.stdout[-2000:])
    raise RuntimeError(set(expected)^actual)
print(len(expected),'seeded mutations refused')
