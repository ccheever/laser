"""A compiler rejection never counts as a killed behavior mutation."""
import os
from pathlib import Path
import subprocess
import sys

edits = {
    'probe_order': ('action: 1, slot: checked)', 'action: 1, slot: 1)'),
    'probe_match': ('action: 2, slot: checked-1)', 'action: 2, slot: checked)'),
    'probe_new': ('action: 3, slot: count)', 'action: 2, slot: count)'),
    'probe_end': ('if checked==count: return GcScratchProbe', 'if checked!=count: return GcScratchProbe'),
    'probe_past': ('if checked>count or (matched', 'if checked<count or (matched'),
    'probe_first': ('(matched and checked==0)', '(matched and checked<=1)'),
    'table_size': ('return gc_scratch_at(types)', 'return types'),
    'table_limit': ('if types>(4294967295-4)/6:', 'if types>=(4294967295-4)/6:'),
    'table_overflow': ('if types>(4294967295-4)/6: return 0', 'if types>(4294967295-4)/6: return 4'),
    'epoch': ('slots[0]+=1', 'slots[0]+=2'),
    'exhaustion': ('if slots[0]==GC_SCRATCH_MAX:', 'if slots[0]!=GC_SCRATCH_MAX:'),
    'busy': ('status: 1, slot:)', 'status: 2, slot:)'),
    'slot_limit': ('status: 2, slot:)', 'status: 1, slot:)'),
    'ticket_limit': ('if slots[2]==GC_SCRATCH_MAX:', 'if slots[2]!=GC_SCRATCH_MAX:'),
    'clear_limit': ('clear and slots[3]==GC_SCRATCH_MAX', 'clear and slots[3]!=GC_SCRATCH_MAX'),
    'nested': ('if slots[gc_scratch_at(i)+2]!=0:', 'if false:'),
    'retry': ('slots[at+1]=epoch-%1', 'slots[at+1]=epoch'),
    'ticket': ('+2]==ticket', '+2]!=ticket'),
    'stale_loan': ('let ticket=slots[2]+1', 'let ticket=as_u64(1)'),
    'retained': ('if used>=slots[at+4]: slots[at+4]=used+1', 'if used>=slots[at+4]: slots[at+4]=used'),
    'repeat': ('!=epoch or repeated','!=epoch or false'),
    'fresh': ('fresh: clear and fresh', 'fresh: false'),
    'charges': ('slots[3]+=1','slots[3]+=0'),
    'proof_open': ('kept!=loaded or kept!=opened', 'kept!=loaded'),
    'proof_load': ('kept!=loaded or kept!=opened', 'kept!=opened'),
    'used': ('keys[count]=slots[at]', 'keys[count]=0'),
    'size': ('if store.len<GC_WORLD_HEAD: return false\n\tfor i', 'if store.len<=GC_WORLD_HEAD: return false\n\tfor i'),
    'column': ('column!=GC_WORLD_TRANSFORM', 'column==GC_WORLD_TRANSFORM'),
    'count': ('if k>=count:', 'if k>count:'),
    'duplicate': ('if occupied:', 'if not occupied:'),
    'short': ('if bytes.len<40:', 'if bytes.len<39:'),
    'end': ('at: bytes.len, column:', 'at: 0, column:'),
    'long': ('if bytes.len>40:', 'if bytes.len>41:'),
    'trailing': ('at: 40, column:', 'at: 39, column:'),
    'closed': ('status: GC_STAGE_CLOSED,', 'status: GC_STAGE_OK,'),
    'stale': ('alive and stored==expected', 'alive and stored!=expected'),
    'generation': ('next+=1', 'next+=0'),
    'retire': ('store[5]=pool.retired','store[5]=0'),
    'ordinal': ('store[at+1]=index','store[at+1]=k'),
    'read': ('bytes.read_u32_le(i*4)', 'bytes.read_u32_le(0)'),
    'present': ('store[at+2]=1','store[at+2]=0'),
    'copy': ('store[dst+3+j]=word','store[dst+3+j]=0'),
    'reopen': ('if store[3]!=0: return false\n\tlet layout=', 'if store[3]==0: return false\n\tlet layout='),
    'capacity': ('plan.count>layout.capacity-store[1]', 'plan.count>=layout.capacity-store[1]'),
    'skip_holes': ('count: n, skip: false', 'count: n, skip: true'),
    'reserve': ('n>layout.break_limit-store[4]', 'n>=layout.break_limit-store[4]'),
    'publish': ('store[0]+=n', 'store[0]+=0'),
    'cancel': ('store[3]=0\n\treturn true', 'store[3]=1\n\treturn true'),
    'remove': ('store[3]!=0 or not gc_world_alive', 'false or not gc_world_alive'),
    'breaks': ('store[4]+=n', 'store[4]+=0'),
    'release': ('store[4]=0\n\treturn true', 'store[4]=1\n\treturn true'),
    'immutable': ('store[3]!=0 or store[4]>=', 'false or store[4]>='),
    'abort': ('let released=gc_staging_cancel(edit store:)', 'let released=false'),
}
suite = 'tests'
if sys.argv[1:] == ['transform']:
    suite = 'transform_tests'
    edits = {
        'insert_during_batch': ('if store[3]!=0: return 3\n\tif not gc_world_alive', 'if false: return 3\n\tif not gc_world_alive'),
        'insert_stale': ('if not gc_world_alive(store:, entity:): return 0', 'if false: return 0'),
        'insert_short': ('if row.len!=10: return 2', 'if row.len!=10: return 1'),
        'insert_word': ('store[slot+3+i]=row[i]', 'store[slot+3+i]=row[0]'),
        'insert_present': ('store[slot+2]=1', 'store[slot+2]=0'),
        'get_absent': ('if not gc_world_has(store:, entity:): return 0', 'if not gc_world_alive(store:, entity:): return 0'),
        'get_short': ('if row.len<10: return 2', 'if row.len<10: return 1'),
        'get_word': ('row[i]=store[slot+3+i]', 'row[i]=store[slot+3]'),
        'remove_during_batch': ('if store[3]!=0: return 3\n\tlet status', 'if false: return 3\n\tlet status'),
        'remove_short': ('if status==1:\n\t\tstore[gc_world_slot', 'if status!=0:\n\t\tstore[gc_world_slot'),
        'remove_keep': ('store[gc_world_slot(entity.index)+2]=0', 'store[gc_world_slot(entity.index)+2]=1'),
        'query_start': ('var i=start\n\twhile i<store[1]', 'var i: u32=0\n\twhile i<store[1]'),
        'query_missing': ('and store[slot+2]!=0:', 'and true:'),
        'query_generation': ('index: i, generation: store[slot]', 'index: i, generation: 0'),
    }
if sys.argv[1:] == ['transform_guard']:
    suite = 'changes_tests'
    edits = {
        'write_batch': ('if store[3]!=0: return gc_guard_refused(4)', 'if false: return gc_guard_refused(4)'),
        'stale_write': ('if not gc_world_has(store:, entity:): return gc_guard_refused(1)\n\treturn gc_guard_acquire(edit stack:, edit terms:, edit tickets:, row: entity.index, write: true)', 'return gc_guard_acquire(edit stack:, edit terms:, edit tickets:, row: entity.index, write: true)'),
        'expired': ('if not gc_guard_live(stack:, tickets:, loan:): return 2', 'if false: return 2'),
        'read_only': ('if gs_stack_get(stack:, slot: loan.slot).mutable==0:', 'if false:'),
        'row_width': ('if row.len!=10 or marks.len==0', 'if row.len<=10 or marks.len==0'),
        'mark_width': ('loan.row>=(marks.len-1)/2', 'loan.row>=(marks.len-1)/3'),
        'equality': ('if same: return 0', 'if same: return 1'),
        'unconditional': ('if compare:\n\t\tvar same=true', 'if true:\n\t\tvar same=true'),
        'raw_compare': ('f32_from_bits(store[slot+3+i])!=f32_from_bits(row[i])', 'store[slot+3+i]!=row[i]'),
        'repeat': ('if marks[at]!=loan.ticket:', 'if true:'),
        'maximal': ('if marks[0]==0xffffffffffffffff: return 4', 'if marks[0]>=0xfffffffffffffffe: return 4'),
        'first_ticket': ('marks[at]=loan.ticket', 'marks[at]=0'),
        'revision': ('marks[at+1]=marks[0]', 'marks[at+1]=0'),
        'last_lane': ('marks[at+1]=marks[0]\n\tfor i in 0..<10:', 'marks[at+1]=marks[0]\n\tfor i in 0..<9:'),
    }
if sys.argv[1:] == ['callbacks']:
    suite = 'callback_tests'
    edits = {
        'resize_stale': ('ticket: loan.ticket): return false\n\tlet width=data.len/((slots.len-4)/6)\n\tif size',
                         'ticket: loan.ticket): return true\n\tlet width=data.len/((slots.len-4)/6)\n\tif size'),
        'resize_full': ('if size>width:', 'if size>=width:'),
        'resize_refusal': ('if size>width: return false', 'if size>width: return true'),
        'resize_grow': ('if size>old:', 'if size<old:'),
        'resize_keep': ('in old..<size:', 'in 0..<size:'),
        'resize_fill': ('data[start+i]=fill', 'data[start+i]=0'),
        'resize_partition': ('data[start+i]=fill', 'data[i]=fill'),
        'resize_capacity': ('if as_u64(size)>slots[at+4]:', 'if as_u64(size)!=slots[at+4]:'),
        'resize_length': ('slots[at+3]=as_u64(size)', 'slots[at+3]=as_u64(old)'),
        'resize_offset': ('slots[at+5]=as_u64(start)\n\tslots[at+3]=as_u64(size)',
                          'slots[at+5]=0\n\tslots[at+3]=as_u64(size)'),
        'even_tick': ('if tick%2!=0:', 'if tick%2==0:'),
        'cost_repeat': ('key: 1, repeated:, fresh: false', 'key: 1, repeated: false, fresh: false'),
        'retry_clear': ('let clear_failed=armed', 'let clear_failed=false'),
        'retry_take': ('\n\t\tarmed=false', '\n\t\tarmed=true'),
        'retry_release': ('success: failure==0', 'success: true'),
        'retry_order': ('failure=2', 'failure=1'),
        'next_type': ('let buffer=gc_world_with_scratch(edit slots:, key: 2', 'let buffer=gc_world_with_scratch(edit slots:, key: 1'),
        'next_step': ('loan: buffer, value: 1', 'loan: buffer, value: 2'),
        'retry_push': ('slots[at+3]=used+1', 'slots[at+3]=used'),
    }
if sys.argv[1:] == ['restore']:
    suite = 'restore_test'
    edits = {
        'capture_ordinary': ('if content and known:', 'if known:'),
        'capture_missing': ('if content and known:', 'if content:'),
        'capture_sealed': ('known: true, digest:)', 'known: true, digest: 0)'),
        'capture_absent': ('known: false, digest: 0', 'known: false, digest: 1'),
        'restore_divisor': ('let slots=words.len/5', 'let slots=words.len/4'),
        'stride': ('words.len%5!=0', 'words.len%4!=0'),
        'short_refusal': ('return 4294967295', 'return 0'),
        'content_fault': ('skip_content and content', 'false'),
        'skip_ordinary': ('skip_content and content', 'skip_content'),
        'restore_unchanged': ('if words[at]==words[at+1]', 'if false'),
        'identity': ('words[at]==words[at+1]', 'words[at]!=words[at+1]'),
        'restore_content': ('let content=words[at+2]!=0', 'let content=false'),
        'restore_known': ('known: words[at+3]!=0', 'known: true'),
        'restore_saved': ('digest: words[at+4]', 'digest: words[at+3]'),
        'deferred_slot': ('words[dst]=as_u64(i)', 'words[dst]=as_u64(writes)'),
        'deferred_mark': ('words[dst+1]=revision', 'words[dst+1]=0'),
        'clear_digest': ('words[dst+2]=0', 'words[dst+2]=1'),
        'install_digest': ('if saved.known:', 'if false:'),
        'stale_digest': ('words[dst+3]=saved.digest', 'words[dst+3]=0'),
        'retained_count': ('return writes', 'return slots'),
    }
if sys.argv[1:] == ['columns']:
    suite = 'columns_test'
    edits = {
        'partial_directory': ('if saved.len%3!=0:', 'if false:'),
        'last_row': ('var hi=saved.len/3', 'var hi=saved.len/6'),
        'lower_advance': ('lo=mid+1', 'lo=mid+2'),
        'upper_cut': ('hi=mid', 'hi=lo'),
        'id_bits': ('let current=saved[at]', 'let current=saved[at]&4294967295'),
        'exact_hit': ('if current<id:', 'if current<=id:'),
        'owner': ('if saved[at+2]!=1:', 'if false:'),
        'owner_tag': ('if saved[at+2]!=1:', 'if saved[at+2]==0:'),
        'slot': ('let slot=saved[at+1]', 'let slot=as_u64(mid)'),
        'slot_overflow': ('if slot>4294967295:', 'if false:'),
        'directory_miss': ('return as_u32(slot)\n\treturn 4294967295', 'return as_u32(slot)\n\treturn 0'),
    }
if sys.argv[1:] == ['writes']:
    suite = 'writes_test'
    edits = {
        'no_owner': ('if strong==0: return 3', 'if strong==0: return 1'),
        'weak_owner': ('strong==1 and weak==0', 'strong==1'),
        'strong_owner': ('strong==1 and weak==0', 'strong<=2 and weak==0'),
        'first_write': ('if written:', 'if not written:'),
        'failed_clone': ('if not unique: return 3', 'if not unique: return 0'),
        'repeat_mark': ('return 0\n\tif unique:', 'return 1\n\tif unique:'),
        'reclone': ('if unique: return 1', 'if unique: return 2'),
        'skip_copy': ('return 2\n\n// One', 'return 1\n\n// One'),
        'digest_option': ('if known: return', 'if not known: return'),
        'digest_value': ('known:, digest:, pending: false', 'known:, digest: 0, pending: false'),
        'digest_clear': ('known:, digest: 0, pending: false', 'known:, digest:, pending: false'),
        'empty_exchange': ('if first and occupied:', 'if first:'),
        'drop_order': ('if first and occupied:', 'if occupied:'),
        'resume': ('pending: true)', 'pending: false)'),
        'exchange_mark': ('revision:, known: false, digest: 0)', 'revision: 0, known: false, digest: 0)'),
        'changed_since': ('return revision>since', 'return revision>=since'),
    }
if sys.argv[1:] == ['directory']:
    suite = 'directory_test'
    edits = {
        'slot_type': ('content[i]==slot', 'content[i]==id'),
        'unsealed': ('sealed=true', 'sealed=false'),
        'sealed_all': ('var sealed=false', 'var sealed=true'),
        'paged_key': ('paged[i]==id', 'paged[i]==slot'),
        'paged_operation': ('callback: i)', 'callback: 0)'),
        'paged_absent': ('callback: 4294967295)', 'callback: 0)'),
        'list_pairs': ('(bases.len&1)!=0', 'false'),
        'list_half': ('let n=bases.len/2', 'let n=bases.len/3'),
        'list_id': ('bases[at]==list', 'bases[at]!=list'),
        'list_overflow': ('base>4294967295-as_u64(index)', 'base>=4294967295-as_u64(index)'),
        'list_checked': ('if base>4294967295-as_u64(index):', 'if false:'),
        'list_index': ('return base+as_u64(index)', 'return base'),
        'list_absent': ('return 4294967296', 'return 4294967297'),
    }
if sys.argv[1:] == ['difference']:
    suite = 'difference_tests'
    edits = {
        'alias': ('left==right', 'left!=right'),
        'dispatch': ('left!=0 and right!=0', 'left!=0 or right!=0'),
        'absent_pair': ('if left==right:', 'if left!=0 and left==right:'),
        'mask': ('left==right', 'as_u32(left)==as_u32(right)'),
        'short': ('if labels.len<13: return 2', 'if labels.len<13: return 1'),
        'exact': ('labels.len<13', 'labels.len<=13'),
        'orientation': ('if left==0:', 'if right==0:'),
        'offset': ('return 6', 'return 7'),
        'present_end': ('0..<13:\n\t\tlabels[i]=first', '0..<12:\n\t\tlabels[i]=first'),
        'absent_end': ('0..<13:\n\t\t\tlabels[i]=second', '0..<12:\n\t\t\tlabels[i]=second'),
        'present': ('b"presentabsent"', 'b"presentabsett"'),
        'absent': ('b"absentpresent"', 'b"absentpresenx"'),
    }
if sys.argv[1:] == ['capabilities']:
    suite = 'capabilities_test'
    edits = {
        'label': ('b"the capability `"', 'b"the resource `"'),
        'reason': ('is not registered;', 'is unregistered;'),
        'hint': ("game's registration", "game's setup"),
        'empty_room': ('dst.len<70', 'dst.len<=70'),
        'name_room': ('name.len>dst.len-70', 'name.len>=dst.len-70'),
        'name': ('at: first, src: name)', 'at: first, src: name.take(0))'),
        'empty': ('if count!=0: action=1', 'if count==0: action=1'),
        'first': ('slot: 0, action:', 'slot: 1, action:'),
        'mode': ('search.write=true', 'search.write=false'),
        'completed': ('search.action!=1 or slot', 'search.action==1 or slot'),
        'wrong_slot': ('slot!=search.slot:', 'slot<search.slot:'),
        'match': ('if matches:', 'if not matches:'),
        'read': ('search.action=2', 'search.action=3'),
        'write': ('search.action=3', 'search.action=2'),
        'advance': ('search.slot=slot+1', 'search.slot=slot+0'),
        'missing': ('search.slot==search.count:', 'search.slot>search.count:'),
    }
if sys.argv[1:] == ['entities']:
    suite = 'entities_test'
    edits = {
        'short_world': ('store.len<GC_WORLD_HEAD: return false\n\tlet n=store[1]', 'store.len<=GC_WORLD_HEAD: return false\n\tlet n=store[1]'),
        'loan_length': ('if n>live.len or', 'if n>=live.len or'),
        'world_capacity': ('n>gc_world_layout(store.len).capacity', 'n>=gc_world_layout(store.len).capacity'),
        'live_flag': ('if store[at+1]!=0: word=', 'if store[at+1]==0: word='),
        'missing_generation': ('word=4294967296+as_u64(store[at])', 'word=4294967296'),
        'old_snapshot': ('live[i]=0', 'live[i]=1'),
        'prune_reused': ('live[index]!=4294967296+generation', 'live[index]==0'),
        'prune_missing': ('index>=live.len or live[index]!=4294967296+generation', 'index<live.len and live[index]!=4294967296+generation'),
        'entity_key': ('word: as_u32(item.key>>32)', 'word: as_u32(item.key)'),
        'decode_key': ('key=(key<<32)|as_u64(src.read_u32_le(at))', 'key=as_u64(src.read_u32_le(at))'),
    }
if sys.argv[1:] == ['proof']:
    suite = 'proof_test'
    edits = {
        'begin_size': ('state.len!=6: return 16', 'state.len<5: return 16'),
        'start_empty': ('if ticks==0: return 0', 'if ticks==0: return 1'),
        'budget': ('state[1]=ticks', 'state[1]=1'),
        'finish_size': ('state.len!=6 or action', 'state.len<5 or action'),
        'finish_empty': ('or action==0 or', 'or action==15 or'),
        'finish_done': ('action>14', 'action>15'),
        'skip_request': ('state[0]!=as_u64(action)', 'state[0]==as_u64(action)'),
        'action_order': ('var next=action+1', 'var next=action+2'),
        'pre_step': ('state[2]=value', 'state[2]=0'),
        'kept_hash': ('state[3]=value', 'state[3]=0'),
        'loaded_hash': ('state[4]=value', 'state[4]=0'),
        'table_size': ('slots.len<4 or slots[1]', 'slots.len<3 or slots[1]'),
        'table_rows': ('slots[1]>as_u64((slots.len-4)/6)', 'slots[1]>as_u64((slots.len-4)/5)'),
        'keys_size': ('slots[1]>as_u64(keys.len)', 'slots[1]>=as_u64(keys.len)'),
        'opened_hash': ('opened: value, edit keys:', 'opened: state[3], edit keys:'),
        'diagnostic': ('state[5]=as_u64(result.count)+1', 'state[5]=as_u64(result.count)'),
        'release': ('next=13', 'next=14'),
        'charge': ('state[1]-=1', 'state[1]-=0'),
        'first_error': ('state[5]!=0: next=15', 'state[5]!=0: next=0'),
        'budget_end': ('state[1]==0: next=0', 'state[1]==0: next=1'),
        'resume': ('else: next=1', 'else: next=2'),
    }
if sys.argv[1:] == ['owned']:
    suite = 'owned_test'
    edits = {
        'row_alias': ('if meta[i]==page: refs+=1', 'if meta[i]==page: refs+=0'),
        'unique_page': ('page: old)==1: return old', 'page: old)!=1: return old'),
        'owner_table': ('meta.len!=9', 'meta.len<9'),
        'page_room': ('bytes<1024', 'bytes<=1024'),
        'tag_loss': ('data[dst+j]=data[src+j]', 'data[dst+j]=0'),
        'clone_count': ('meta[6]+=1\n\t\tmeta[col]', 'meta[6]+=0\n\t\tmeta[col]'),
        'row_limit': ('row>=64 or op>2', 'row>=63 or op>2'),
        'text_room': ('value.len>16-size', 'value.len>=16-size'),
        'existing_owner': ('if size!=0: return false', 'if false: return false'),
        'release_tag': ('data[dst]=0\n\t\tmeta[7', 'data[dst]=1\n\t\tmeta[7'),
        'release_kind': ('meta[7+col%2]+=1', 'meta[8]+=1'),
        'append_bytes': ('data[dst+size+i]=value[i]', 'data[dst+size+i]=0'),
        'lose_append': ('as_u8(size+value.len)', 'as_u8(size)'),
        'owner_count': ('if op==0: meta[6]+=1', 'if op==0: meta[6]+=0'),
        'manual_leak': ('if gc_owned_size(data:, page: loose)!=0:', 'if false:'),
        'late_release': ('meta[8]+=gc_owned_size(data:, page: fragile)', 'meta[8]+=0'),
        'wrong_share': ('next=meta[src*2+j]', 'next=meta[dst*2+j]'),
        'read_bytes': ('if data[at+1+i]!=value[i]:', 'if false:'),
        'stale_row': ('as_u32(data[at])!=value.len+1', 'as_u32(data[at])<value.len+1'),
    }
if sys.argv[1:] == ['games']:
    suite = 'games_test'
    edits = {
        'pushed_tick': ('loan: first, value: tick)', 'loan: first, value: tick+1)'),
        'total': ('game[2]+=game[first.slot]', 'game[2]+=0'),
        'borrow': ('let again=gc_world_with_scratch(edit slots:, key: 1', 'let again=gc_world_with_scratch(edit slots:, key: 2'),
        'leak': ('game[leak.slot]=s+1', 'game[leak.slot]=s'),
        'cancel': ('game[2]=n-s', 'game[2]=n'),
        'delayed': ('game[3]=s', 'game[3]=0'),
        'open': ('opened[3]=kept[3]', 'opened[3]=0'),
        'rebuild': ('loaded[3]=0', 'loaded[3]=kept[3]'),
        'loaded': ('loaded[2]=kept[2]', 'loaded[2]=0'),
        'salt': ('var seed: u64=7','var seed: u64=6'),
        'present': ('word: 9)\n\tlet present', 'word: 8)\n\tlet present'),
        'transform': ('total: transforms)\n\treturn gc_twin_finish(s)', 'total: 0)\n\treturn gc_twin_finish(s)'),
    }
if sys.argv[1:] == ['resource_text']:
    suite = 'resource_text_tests'
    edits = {
        'short': ('text.len<128', 'text.len<127'),
        'zero': ('or status==0 or', 'or status==5 or'),
        'end': ('or status>4:', 'or status>5:'),
        'read': ('status>2 and not write', 'status>3 and not write'),
        'name': ('if status==4:', 'if status==3:'),
        'unset': (' is not set', ' is absent'),
        'operation': ('if write:', 'if not write:'),
        'writer': ('is borrowed, so', 'is borrowed and'),
        'reader': ('is being written', 'is changing'),
        'frozen': ('world is read-only', 'world is frozen'),
        'content': ('is immutable', 'is constant'),
        'split': ('let split=p', 'let split=p-1'),
        'unlisted': ('a list this game does not register', 'an unregistered list'),
        'fixed': ('if text.len<fixed:', 'if text.len<=fixed:'),
        'exact': ('name.len>text.len-fixed', 'name.len>=text.len-fixed'),
        'delivery': ('if not delivery and name.len', 'if name.len'),
        'open': ('text[0]=96', 'text[0]=39'),
        'offset': ('var at: u32=1', 'var at: u32=0'),
        'omit': ('if not delivery:', 'if delivery:'),
        'append': ('at:, src: suffix)', 'at: 0, src: suffix)'),
    }
if sys.argv[1:] == ['emission']:
    suite = 'emission_tests'
    edits = {
        'category': ('event>2 or declaration>2', 'event>3 or declaration>2'),
        'answer': ('or declaration>2:', 'or declaration>3:'),
        'schema': ('(event!=1 or frozen)', '(event!=1 and frozen)'),
        'read_only': ('if frozen:', 'if not frozen:'),
        'charge': ('action: event+2', 'action: event+1'),
        'ask': ('action: 1, split: 0', 'action: 2, split: 0'),
        'missing': ('if declaration==1:', 'if declaration==2:'),
        'kind': ('split: at, written: n', 'split: n, written: n'),
        'message': ('b"a message"', 'b"a cue"'),
        'cue': ('event==1: p=gd_copy', 'event==0: p=gd_copy'),
        'break': ('b"a break"', 'b"a jump"'),
        'detail': ('only read the world', 'cannot change the world'),
        'short': ('if text.len<128: return bad\n\t\tvar p', 'if text.len<127: return bad\n\t\tvar p'),
        'name_space': ('if text.len<128: return bad\n\t\t\tlet at', 'if text.len<127: return bad\n\t\t\tlet at'),
    }
if sys.argv[1:] == ['diagnostics']:
    suite = 'message_tests'
    edits = {
        'busy_room': ('if dst.len<57', 'if dst.len<=57'),
        'busy_name': ('name.len>dst.len-57', 'name.len>=dst.len-57'),
        'busy_copy': ('at: start, src: name)', 'at: start, src: name.take(0))'),
        'busy_label': ('src: b"scratch `"', 'src: b"Scratch `"'),
        'busy_reason': ('src: b"` is already in use', 'src: b"` is already in use!'),
        'busy_hint': ('src: b"` is already in use; use a distinct', 'src: b"` is already in use; use a second'),
        'empty': ('if count!=0:', 'if count==0:'),
        'label': ('changes the hash at tick', 'changes the hash by tick'),
        'recovery': ('overwrite it before reading', 'overwrite it before writing'),
        'decimal': ('n: tick)', 'n: tick+%1)'),
        'quotes': ('dst[0]=34', 'dst[0]=39'),
        'order': ('if index+1<count:', 'if index+1<=count:'),
        'escape': ('return (lo&1)!=0', 'return (lo&1)==0'),
        'tab': ('if x==9:', 'if x==11:'),
        'pair': ('192|(x>>6)', '193|(x>>6)'),
        'triple': ('224|(x>>12)', '225|(x>>12)'),
        'quad': ('240|(x>>18)', '241|(x>>18)'),
        'surrogate': ('scalar>=55296', 'scalar>55296'),
        'range': ('scalar>1114111', 'scalar>1114112'),
        'room': ('if dst.len<128:', 'if dst.len<127:'),
    }
text = Path(suite+'.lsrk').read_text()
for name, (old, new) in edits.items():
    assert text.count(old) == 1, (name, old)
    f = Path(f'mut_{name}.lsrk')
    f.write_text(text.replace(old, new))
    p = subprocess.run([os.environ['LASER'], 'test', str(f), '--target=native64'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    f.with_suffix('.log').write_text(p.stdout)
    if p.returncode == 0 or 'FAIL test_gc_' not in p.stdout:
        raise SystemExit(f'Surviving or invalid mutation {name}\n{p.stdout[:350]}')
    f.unlink()
    print('rejected', name, flush=True)
