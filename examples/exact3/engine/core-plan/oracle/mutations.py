# Each edit must compile, then lose a three-arm parity test.
EDITS={
    'generation_start':('s.estimate=estimate','s.estimate=0'),
    'duplicate':('msg[8]=as_u64(i)\n\t\t\treturn 3','msg[8]=as_u64(i)\n\t\t\treturn 4'),
    'existing':('hash:)!=CP_MISS: return 3','hash:)!=CP_MISS: return 4'),
    'position':('return p-s.base-s.head','return p-s.base'),
    'swap_end':('key:, front: op==6','key:, front: op==5'),
    'empty_pop':('msg[0]=0\n\tif (front','msg[0]=1\n\tif (front'),
    'retire':('s.active_bytes-=leaf.count','s.active_bytes-=leaf.count\n\ts.generation+=1'),
    'preserve':('leaf=nodes.at(s.start+s.base+s.head+old)','leaf=cp_index_vacant()'),
    'rebuild':('return cp_index_finite(f64_from_bits(root.bits))','return true'),
    'row_undo':('nodes[p]=entry.old','let ignored=entry.old'),
    'membership_undo':('s=saved\n','s=saved\n\ts.epoch=42\n'),
    'commit':('s.armed=false\n\ts.journal_work','s.generation=7\n\ts.armed=false\n\ts.journal_work'),
    'prefix':('if remaining>=span:','if remaining>span:'),
    'find':('if not inclusive and after==offset:','if inclusive and after==offset:'),
    'min_epoch':('if min_epoch>=s.epoch:', 'if min_epoch>s.epoch:'),
    'stale':('if not cp_index_token_matches','if cp_index_token_matches'),
    'measure_overflow':('at:, value: height): return 5\n\t\tif','at:, value: height): return 4\n\t\tif'),
    'row_epoch':('row.measured=s.epoch','row.measured=0'),
    'missing_key':('if i==CP_MISS: return 4','if i==CP_MISS: return 3'),
    'invalidate':('row.generation=s.generation','row.generation=0'),
    'all_epoch':('s.epoch+=1','s.epoch+=2'),
    'noise':('d<=0.01','d<=0.001'),
    'zero_noise':('if (h==0.0)!=(size==0.0): return false','if (h==0.0)!=(size==0.0): return true'),
    'spread':('let part=delta/u32_to_f64(count)','let part=delta'),
    'resize':('row.bits=next.estimate','row.bits=0'),
    'padding':('s.leading=size','s.leading=0'),
    'max_offset':('total+trailing-viewport','total-viewport'),
    'anchor':('maximum-at<1.0','maximum-at<=1.0'),
    'survivor':('let within=f64_from_bits(msg[2])+(f64_from_bits(msg[1])-prefix)','let within=f64_from_bits(msg[2])'),
    'restore':('shift=prefix-f64_from_bits(msg[1])','shift=1.0'),
    'zero_band':('if s.zeros==0: return ranges.push(band)','if s.zeros>=0: return ranges.push(band)'),
    'pin':('for i in 4..<6:', 'for i in 4..<5:'),
    'visible':('msg[1]=visible', 'msg[1]=overscan'),
    'overscan':('end+f64_from_bits(msg[3])','end'),
    'merge':('if as_u32(item)<lo: break','if as_u32(item)<=lo: break'),
    'splice_fresh':('row.generation=next.generation','row.generation=0'),
    'splice_reuse':('row=nodes.at(s.start+s.base+s.head+old)','row=nodes.at(s.start+s.base+s.head+old)\n\t\t\t\trow.bits=0'),
    'splice_duplicate':('msg[8]=as_u64(j)\n\t\t\t\treturn 3', 'msg[8]=as_u64(j)\n\t\t\t\treturn 4'),
    'preview_leaf':('view[leaf].bits=value','view[leaf].bits=0'),
    'preview_cleanup':('while view.len>mark: view.pop()', 'if view.len<mark: view.pop()'),
    'preview_work':('s.entries+=2\n\t\tbranch.bits', 's.entries+=1\n\t\tbranch.bits'),
    'preview_total':('return view.at(0).bits', 'return nodes.at(s.start+1).bits'),
    'preview_skip':('if f64_from_bits(value)==f64_from_bits(old): return 0','if false: return 0'),
    'tree_visits':('op==33: msg[8]=s.visits','op==33: msg[8]=0'),
    'negative_zero':('if height==0.0: msg[3]=0','if height==0.0: msg[3]=msg[3]'),
    'read_work':('s.entries+=1\n\treturn nodes.at(s.start+at)','s.entries+=2\n\treturn nodes.at(s.start+at)'),
    'work_output':('op==33: msg[8]=s.visits\n\tmsg[9]=s.entries','op==33: msg[8]=s.visits\n\tmsg[9]=0'),
    'keyed_token':('if row.measured==s.epoch: msg[3]=1','if row.measured==s.epoch: msg[3]=0'),
    'keyed_measure':('if op==29: return cp_index_measure','if op==29 and at!=CP_MISS: return cp_index_measure'),
    'order':('ends[i]=offset','ends[i]=0'),
    'copy':('dst[j]=bytes.at(row.first+j)','dst[j]=0'),
    'diagnostic':('unknown collection key:', 'missing collection key:'),
    'capacity':('n>1073741824: return false','n>1073741824: return true'),
    'utf8':('if base_validate(key)!=as_u64(key.len): return 8\n\tlet hash=cp_index_hash(key)','if base_validate(key)!=as_u64(key.len): return 3\n\tlet hash=cp_index_hash(key)'),
    'generation_limit':('if s.generation==CP_UNUSED: return 7\n\tif (front','if s.generation==CP_UNUSED: return 6\n\tif (front'),
    'epoch_limit':('if s.epoch==CP_UNUSED: return 7','if s.epoch==CP_UNUSED: return 6'),
}

EDITS.update({
    "copy_charge": ("as_u64(rows)+as_u64(s.base)*4", "as_u64(rows)+as_u64(s.base)*2"),
    "copy_bytes": ("if not text.push(byte):", "if not text.push(0):"),
    "copy_busy": ("s.base==0 or s.armed or s.start", "s.base==0 or s.start"),
    "copy_undo": ("while tree.len>0: tree.pop()", "while tree.len>1: tree.pop()"),
    "copy_trim": ("let empty=cp_index_trim(edit nodes: tree, edit bytes: text, n: 0, m: 0", "let empty=cp_index_trim(edit nodes: tree, edit bytes: text, n: 0, m: 1"),
})

EDITS.update({
    "span_exact": ("if first>CP_MISS-cap:", "if first>=CP_MISS-cap:"),
    "span_overflow": ("if first>CP_MISS-cap:", "if false:"),
})

EDITS.update({
    "arm_copy_saved": ("checkpoint=saved", "checkpoint=s"),
    "arm_copy_log": ("for i in 0..<undo.len:", "for i in 0..<undo.len/2:"),
    "arm_copy_charge": ("cp_index_copy_cost(s)+s.journal_work", "cp_index_copy_cost(s)"),
    "arm_copy_tree": ("as_u64(old.base)*4", "as_u64(old.base)*2"),
    "arm_copy_rows": ("next.journal_work+=cp_index_copy_cost(s)", "next.journal_work+=0"),
    "arm_copy_refusal": ("while log.len>0: log.pop()", "while log.len>1: log.pop()"),
    "arm_copy_cleanup": ("let clear=cp_index_trim(edit nodes: tree, edit bytes: text, n: 0", "let clear=cp_index_trim(edit nodes: tree, edit bytes: text, n: 1"),
})

EDITS.update({
    "collision": ("if bytes.at(first+i)!=key[i]: return false", "if false: return false"),
    "collision_anchor": ("if bytes.at(row.first+i)!=bytes.at(prior.first+i):", "if false:"),
})

EDITS.update({
    "range_spread": ("if n>s.length: n=s.length", "if true: n=s.length"),
    "splice_unused": ("if first!=keys.len: return 8", "if false: return 8"),
    "splice_reversed": ("if msg[0]>msg[1] or msg[1]>as_u64(s.length)", "if msg[1]>as_u64(s.length)"),
    "splice_odd": ("or (moves.len&1)!=0: return 8", ": return 8"),
})

EDITS.update({
    'map_order': ('inverse[pos]=i', 'inverse[pos]=pos'),
    'map_short': ('if ends.len%2!=0: return 8', 'if false: return 8'),
    'map_duplicate': ('pos>=n or inverse.at(pos)!=CP_MISS', 'pos>=n'),
    'map_stride': ('stride=2\n', 'stride=1\n'),
    'map_total': ('next.entries+=as_u64(n)*2+1', 'next.entries+=as_u64(n)*2'),
    'map_end_rows': ('old>=s.front and old<s.length-s.back', 'old<s.length'),
    'map_prefix': ('if not indexed: prefix=as_u64(i)+1', 'if false: prefix=as_u64(i)+1'),
    'splice_slices': ('as_u64(kept_total)*2+as_u64(n)+1', 'as_u64(kept_total)+as_u64(n)+1'),
    'splice_copy': ('s.entries+=cost\n\tvar next=s', 's.entries+=0\n\tvar next=s'),
})

EDITS.update({
    "splice_reject_prefix": ("s.entries=next.entries+as_u64(start)", "s.entries=next.entries"),
    "splice_reject_order": ("s.entries=next.entries-as_u64(kept_total)", "s.entries=next.entries"),
    "splice_reject_undo": ("s.entries+=as_u64(count_old)\n\t\t\tlet _=cp_index_rebuild(edit s:, edit nodes:)", "s.entries+=as_u64(count_old)"),
})

EDITS.update({
    "replace_reject_prefix": ("next.entries+=prefix", "s.entries+=prefix\n\tnext.entries+=prefix"),
    "replace_reject_work": ("s.entries=next.entries\n\t\treturn 5", "s.entries=0\n\t\treturn 5"),
    "replace_anchor_prefix": ("next.entries+=s.entries-before", "next.entries+=0"),
})

EDITS.update({
    "ends_duplicate": ("if status==3 or status==5 or status==7:", "if status==5 or status==7:"),
    "ends_resize": ("s.entries=next.entries\n\t\ts.front=0", "s.entries=next.entries\n\t\ts.front=1"),
    "resize_root": ("next.entries+=1+as_u64(n)*2", "next.entries+=as_u64(n)*2"),
    "resize_whole": ("s.entries+=copied", "s.entries+=0"),
})

EDITS.update({
    "loan_token": ("or header.bits!=msg[0]", "or false"),
    "loan_borrow": ("if pool.live!=0:", "if false:"),
    "loan_reclaim": ("if at!=handle and node.right!=CP_MISS:", "if false:"),
    "loan_root": ("if status==0: view[handle].left=pool.root", "if status==0: view[handle].left=CP_MISS"),
    "loan_exhaustion": ("if pool.generation==CP_MISS: return 7", "if pool.generation==CP_MISS: return 6"),
})

EDITS.update({
    "charge_buffer": ("if i>=s.front and i<s.length-s.back: return 1", "if i<s.length: return 1"),
    "charge_repeat": ("if row.bits==msg[3]: s.entries+=cost", "if row.bits==msg[3]: s.entries+=0"),
    "charge_epoch": ("if both: s.entries+=2", "if true: s.entries+=2"),
    "charge_spread": ("s.entries+=2*cp_index_row_charge(s:, i:)", "s.entries+=cp_index_row_charge(s:, i:)"),
    "charge_denoised": ("if op==49: s.entries+=cp_index_row_charge(s:, i:)", "if op==49: s.entries+=0"),
    "charge_gap": ("msg[2]=s.gap", "msg[2]=s.leading"),
    "charge_borrow": ("s.entries+=1\n\t\t\tmsg[0]=1", "s.entries+=0\n\t\t\tmsg[0]=1"),
})

EDITS.update({
    "ends_growth": ("if status!=0 and status!=5:", "if status!=0:"),
    "ends_pop_reads": ("s.entries+=depth_work/5", "s.entries+=0"),
    "ends_restore_leaf": ("s.rollback_work+=depth_work", "s.rollback_work+=depth_work+1"),
    "ends_restore_tree": ("work+=5", "work+=4"),
    "ends_restore_charge": ("s.entries=restored", "s.entries=0"),
    "ends_checkpoint": ("s.rollback_work=0", "s.rollback_work=1"),
})

EDITS.update({
    "lifetime_tree": ("if next.base==s.base: next.tree_visits=s.tree_visits", "if false: next.tree_visits=s.tree_visits"),
    "lifetime_arm": ("if s.armed and s.saved_visits==CP_UNUSED:", "if s.armed:"),
    "lifetime_rollback": ("s.tree_visits=visits", "s.tree_visits=0"),
    "lifetime_rebuild": ("next.rebuilds+=1", "next.rebuilds+=0"),
    "lifetime_grow": ("s.tree_visits=0\n\ts.base=base", "s.tree_visits=1\n\ts.base=base"),
})

EDITS.update({
    'error_width': ('if as_u64(dst.len)<size: return size', 'if as_u64(dst.len)<=size: return size'),
    'error_short': ('if as_u64(dst.len)<size: return size', 'if as_u64(dst.len)<size: return 0'),
    'error_utf8': ('if base_validate(key)!=as_u64(key.len): return 0', 'if false: return 0'),
    'error_suffix': ('dst[text.len+i]=key[i]', 'dst[text.len+i]=key[0]'),
    'error_variant': ('if code==3: return cp_index_write_error', 'if code==4: return cp_index_write_error'),
})

EDITS.update({
    'anchor_call_invalid': ('not follows and cp_index_port_status(viewport)==0', 'not follows'),
    'anchor_call_end': ('and not follows and cp_index_port_status(viewport)', 'and cp_index_port_status(viewport)'),
    'anchor_call_missing': ('old!=as_u64(CP_MISS) and not follows', 'not follows'),
    'anchor_maximum_read': ('s.entries+=1\n\tlet follows=', 's.entries+=0\n\tlet follows='),
    'anchor_no_survivor': ('if row==CP_MISS: s.entries+=1', 'if row==CP_MISS: s.entries+=0'),
    'anchor_no_row': ('else: s.entries+=1\n\t\telse:\n\t\t\tlet row=as_u32(msg[7])', 'else: s.entries+=0\n\t\telse:\n\t\t\tlet row=as_u32(msg[7])'),
    'anchor_contains': ('s.entries+=1\n\tif after<offset:', 's.entries+=0\n\tif after<offset:'),
    'anchor_descent': ('if not inclusive and after==offset: return CP_MISS\n\ts.entries+=1', 'if not inclusive and after==offset: return CP_MISS\n\ts.entries+=0'),
})

EDITS.update({
    'pins_none': ('if present==0: return as_u64(CP_MISS)', 'if name.len==0: return as_u64(CP_MISS)'),
    'pins_right': ('name: second, present: msg[5]', 'name: first, present: msg[5]'),
    'pins_presence': ('if msg[4]>1 or msg[5]>1: return 8', 'if msg[4]>2 or msg[5]>2: return 8'),
    'pins_text': ('or base_validate(second)!=as_u64(second.len)', 'or false'),
    'pins_reads': ('s.entries+=2\n\tlet maximum=', 's.entries+=1\n\tlet maximum='),
    'pins_account': ('s.entries+=1\n\treturn as_u64(cp_index_lookup', 's.entries+=0\n\treturn as_u64(cp_index_lookup'),
    'pins_visits': ('\n\tmsg[8]=s.visits\n\tmsg[9]=s.entries', '\n\tmsg[8]=0\n\tmsg[9]=s.entries'),
})

EDITS.update({
    'observer_replace': ('s.entries+=msg[0]', 's.entries=msg[0]'),
    'observer_input': ('s.entries+=msg[0]', 's.entries+=msg[1]'),
    'observer_reply': ('msg[0]=s.entries\n\t\treturn 0', 'msg[0]=s.visits\n\t\treturn 0'),
})
EDITS['observer_guard'] = ('if s.base!=0: return 8\n\t\ts.entries+=msg[0]', 'if s.base==0: return 8\n\t\ts.entries+=msg[0]')

EDITS.update({
    'snapshot_sort': ('if x!=y: return x<y', 'if x!=y: return x>y'),
    'snapshot_prefix': ('return left.count<right.count', 'return left.count>right.count'),
    'snapshot_positions': ('as_u64(at-offset)', 'as_u64(at)'),
    'snapshot_epoch': ('dst[2]=s.epoch', 'dst[2]=s.generation'),
    'snapshot_row': ('dst[j+1]=row.generation', 'dst[j+1]=row.measured'),
    'snapshot_measurement': ('dst[j+2]=row.measured', 'dst[j+2]=0'),
    'snapshot_sums': ('dst[sums+i]=node.bits', 'dst[sums+i]=node.measured'),
    'snapshot_epochs': ('dst[sums+size+i]=node.measured', 'dst[sums+size+i]=0'),
    'snapshot_work': ('as_u64(n-s.front-s.back)', 'as_u64(n)'),
    'snapshot_size': ('if as_u64(dst.len)<required: return required', 'if as_u64(dst.len)<required: return 0'),
})

EDITS.update({
    "exhaust_duplicate": ("if next.generation==CP_UNUSED: exhausted=true", "if next.generation==CP_UNUSED: return 7"),
    "exhaust_keys": ("s.entries=next.entries+as_u64(n)", "s.entries=next.entries"),
    "exhaust_tail": ("if not exhausted and old>=s.front", "if old>=s.front"),
    "exhaust_splice": ("s.entries=as_u64(start)+next.entries", "s.entries=next.entries"),
})

EDITS.update({
    "refill_gap": ("let normalized=f64_from_bits(next.gap)", "let normalized=gap"),
    "refill_origin": ("s.head=(s.base-s.length)/2", "s.head=s.head"),
    "refill_reads": ("s.entries+=as_u64(count_old)", "s.entries+=as_u64(count_old)+1"),
    "refill_measure": ("let leaf=nodes.at(old+i)", "var leaf=nodes.at(old+i)\n\t\t\t\tleaf.measured=123"),
})
