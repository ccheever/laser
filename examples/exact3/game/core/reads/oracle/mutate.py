"""A mutation counts only when it compiles and a named K test rejects it."""
from pathlib import Path
import re
import sys
import os
import subprocess

from parity import completed

# Each run keeps the private tests and one indicated full recorder batch.
edits = {
    'finish_active': ('if aborted or panicking: return 2', 'if aborted or panicking: return 3'),
    'lookup_first': ('for i in 0..<ids.len:', 'for i in 1..<ids.len:'),
    'query_owner': ('row: op<=2 or op==17', 'row: op<=3 or op==17'),
    'identity_high': ('return a.stamp==b.stamp', 'return as_u32(a.stamp)==as_u32(b.stamp)'),
    'unknown_absence': ('if status==2: return gc_read_text', 'if status>=2: return gc_read_text'),
    'wake_target': ('return op==6 and target!=0', 'return op==6 and target>1'),
    'subtree_end': ('if step==3: return gc_read_len()', 'if true: return gc_read_len()'),
    'before_tuple': ('if tag==GC_READ_BEFORE: return 3', 'if tag==GC_READ_BEFORE: return 2'),
    'missing_text': ('name: b"has no"', 'name: b"has NO"'),
    'wide_row': ('GC_READ_ROW, a: x, b: y','GC_READ_ROW, a: as_u64(as_u32(x)), b: y'),
    'wide_owner': ('used: bank.words, slot: effect.a', 'used: bank.words, slot: as_u64(as_u32(effect.a))'),
    'wide_has': ('if slot/64>as_u64(spill.len):', 'if false:'),
    'wide_contract': ('if limit>last/4:', 'if limit>=last/4:'),
    'window_word': ('offset: slot/64-1', 'offset: slot/64'),
    'window_bit': ('local: 64+slot%64', 'local: 64'),
    'dt_f64_div': ('return one/rate', 'return f64_to_f32(1.0/u32_to_f64(hz))'),
    'transform_offset': ('return gc_world_slot(entity.index)+3', 'return gc_world_slot(entity.index)+4'),
    'empty_false': ('if op==9 and gc_world_is_empty(store):', 'if op==9 and false:'),
    'len_constant': ('if op==8: return gc_world_len(store)', 'if op==8: return 2'),
    'row_name': ('name: b"Row"', 'name: b"Xyz"'),
    'life_name': ('name: b"Life"', 'name: b"Look"'),
    'tree_filter': ('if (gc_tree_dependency(op)&', 'if (as_u32(127)&'),
    'tree_row': ('row: bit==0', 'row: false'),
    'tree_epoch': ('tag: GC_READ_EPOCH, a: index', 'tag: GC_READ_LIFE, a: index'),
    'tree_reset': ('bit==4: dep=', 'bit==40: dep='),
    'tree_pose': ('bit==5: dep=gc_read_pages(pose)', 'bit==5: dep=gc_read_pages(links)'),
    'tree_lives': ('bit==6: dep=gc_read_len()', 'bit==6: dep=gc_read_alive(entity.index)'),
    'tree_unknown': ('if op>5 or bit>=7', 'if op>6 or bit>=7'),
    'width': ('if x==0: return z<=last', 'if x==0: return z<last'),
    'required_live': ('if alive: return 1\n\treturn 2', 'if alive: return 2\n\treturn 2'),
    'required_absent': ('if present: return 0\n\tif alive:', 'if present: return 1\n\tif alive:'),
    'step_limit': ('if step>=gc_read_steps(op)', 'if step>gc_read_steps(op)'),
    'invalid_target': ('if effect.target>3: return false','if effect.target>3: return true'),
    'strict': ('now<threshold','now<=threshold'),
    'owner_generation': ('owner.generation==generation','true'),
    'owner_index': ('owner.index==as_u32(dep.b)','true'),
    'owner_required': ('row and context.owned','row and true'),
    'outside': ('target=3','target=2'),
    'inactive': ('if context.active:', 'if true:'),
    'unobserved': ('context.recording and','true and'),
    'observer': ('==GC_READ_BIND', '!=GC_READ_BIND'),
    'access_plain': ('if not recording: return GC_READ_PLAIN','if recording: return GC_READ_PLAIN'),
    'access_prior': ('return GC_READ_PRIOR','return GC_READ_ON_SUCCESS'),
    'access_post': ('if op==4: return GC_READ_ON_SUCCESS','if op==4: return GC_READ_PRIOR'),
    'access_bind': ('if op==3: return GC_READ_BIND','if op==3: return GC_READ_PLAIN'),
    'access_unknown': ('if op>17: return GC_READ_FULL','if op>18: return GC_READ_FULL'),
    'schema': ('ids[i]==id','ids[i]!=id'),
    'schema_missing': ('return i\n\treturn GC_READ_FULL','return i\n\treturn 0'),
    'inline': ('first: first|bit','first: bit',8),
    'spill': ('spill[at]=spill[at]|bit','spill[at]=bit',8),
    'slot_boundary': ('if slot<64: return GcReadState', 'if slot<=64: return GcReadState',8),
    'mask_length': ('if slot/64>used: return slot/64','if slot/64>used: return used',8),
    'mask_capacity': ('if need>as_u64(spill.len):', 'if need>=as_u64(spill.len):',8),
    'slot_test': ('return ((word>>as_u32(slot%64))&1)!=0','return true'),
    'clear': ('first: 0, words: 0, count: 0','first: 1, words: 0, count: 0'),
    'old_words': ('spill: spill.take(bank.words)','spill: spill'),
    'missing_word': ('index>spill.len: return 0','index>spill.len: return 1'),
    'shrink': ('capacity>limit*4','capacity>=limit*4'),
    'shrink_empty': ('if limit==0: limit=1','if limit==0: limit=0'),
    'short_bank': ('if count>capacity or', 'if count>=capacity or'),
    'full_bank': ('if count==capacity: return GC_READ_FULL','if count==capacity: return count'),
    'invalid_tag': ('tag>=GC_READ_NONE: return GC_READ_FULL','tag>GC_READ_NONE: return GC_READ_FULL'),
    'tag_distinct': ('entries[at]!=as_u64(tag)', 'false'),
    'key_distinct': ('entries[at+1]==a and','true and'),
    'index_distinct': ('and entries[at+2]==b','and true'),
    'entry_order': ('entries[at+1]=a\n\tentries[at+2]=b','entries[at+1]=b\n\tentries[at+2]=a'),
    'earliest': ('if a<entries[at+1]:','if a>entries[at+1]:'),
    'explicit_before': ('if earliest and tag==','if tag=='),
    'wake': ('return op==6 and target!=0','return false'),
    'missed_wake': ('return op==6 and target!=0','return op==6',5),
    'time_hi': ('if high: return as_u32(tick>>32)','if high: return as_u32(tick)'),
    'time_lo': ('return as_u32(tick)\n','return as_u32(tick>>32)\n'),
    'duration': ('return one/rate','return rate'),
    'hz': ('return hz\n','return 0\n'),
    'lifetime': ('return a.stamp==b.stamp','return true'),
    'lazy': ('return not initialized','return initialized'),
    'debug': ('let name=b"WorldInstance"', 'let name=b"WorldInstancE"'),
    'diagnostic': ('name: b"Revision"', 'name: b"Resource"'),
    'group': ('if tag==GC_READ_BEFORE: return 6','if tag==GC_READ_BEFORE: return 7'),
    'slot': ('return tag==GC_READ_ROW or tag==GC_READ_COLUMN','return tag==GC_READ_ROW'),
    'order_tag': ('if tag<other: return -1','if tag<other: return 1'),
    'order_key': ('if a<x: return -1','if a<x: return 1'),
    'order_index': ('if b<y: return -1','if b<y: return 1'),
    'abort': ('if aborted or panicking:', 'if aborted:'),
    'latched': ('if aborted or panicking:', 'if panicking:'),
    'cancelled': ('if recorder.aborted:', 'if false:'),
    'cursor': ('if cursor>steps or','if false or'),
    'retry': ('remaining: as_u64(steps-i)', 'remaining: 0'),
    'invalid_op': ('if x>=11: return false','if x>11: return false'),
    'subtree_order': ('step==1: return gc_read_pages(membership)','step==1: return gc_read_pages(links)'),
    'subtree_life': ('if op==15: return 4','if op==15: return 3'),
    'reuse': ('if not gc_world_has(store:, entity:):', 'if false:'),
    'alive': ('op==7 and gc_world_alive', 'op==7 and not gc_world_alive'),
}
for op, name in enumerate(['get','require','has','filter','resource','tick','before','life','lives',
                           'empty','revision','changed','marked','changed_pages','pages','subtrees']):
    # Exact line anchor avoids matching the op tests in the replay driver.
    pattern = f'\n\tif op=={op}' + (' and gc_read_before' if op==6 else ': return gc_read_')
    edits['route_'+name] = (pattern, pattern.replace(f'=={op}', '==90'))
for batch, bit in enumerate([10,11,12,13,14,15,16], 1):
    if bit==10:
        edits['fault_row']=('var bit: u32=10','var bit: u32=11',batch)
    else:
        edits['fault_'+str(bit)]=(f': bit={bit}\n', ': bit=10\n', batch)


def mutations():
    text = Path('tests.lsrk').read_text()
    prefix, batches = text.split('const GC_READ_BATCH_0:', 1)
    batches = re.split(r'(?=const GC_READ_BATCH_\d+:)', 'const GC_READ_BATCH_0:'+batches)[1:]
    batches[-1]=batches[-1].split('pub fn test_gc_read_clock_')[0]
    assert len(batches)==11
    failures = []
    for name, (old, new, *batch) in edits.items():
        src = prefix + batches[batch[0] if batch else 0]
        if src.count(old)!=1:
            failures.append((name,'mutation anchor matches '+str(src.count(old))))
            continue
        path = Path('mut_'+name+'.lsrk')
        changed = src.replace(old,new)
        path.write_text(changed)
        p = subprocess.run([os.environ['LASER'], 'test', path, '--target=native64', '--json'],
                           stdout=subprocess.PIPE, text=True)
        path.with_suffix('.log').write_text(p.stdout)
        _, failed = completed(path, changed, p.stdout)
        if p.returncode == 1 and any(test.startswith('test_gc_read_') for test in failed):
            print('rejected',name,flush=True)
            path.unlink()
        else:
            failures.append((name,p.stdout[:400]))
    if failures:
        sys.exit(f'Invalid or surviving mutations {failures}')


if __name__=='__main__':
    mutations()
