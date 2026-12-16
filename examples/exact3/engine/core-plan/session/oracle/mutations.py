EDITS = {
    "clock_limit": ("now>9007199254740991.0", "now>=9007199254740991.0"),
    "negative_delta": ("step<=0.0: step=0.0", "step==0.0: step=0.0"),
    "finite": ("if not cp_session_finite(delta): return 3", "if not cp_session_finite(delta): return 4"),
    "launch": ("now>=0.0 and now<=", "now>0.0 and now<="),
    "column": ("if not column: return 2", "if not column: return 1"),
    "mount": ("(selection&4)!=0 and needs", "(selection&4)!=0 or needs"),
    "generation": ("if walk.at(i)==parent:", "if as_u32(walk.at(i))==as_u32(parent):"),
    "detach": ("walk[i]=last", "walk[i]=parent"),
    "replace": ("walk[i+1]=child", "if i==n: walk[i+1]=child"),
}

EDITS.update({
    "pack_tail": ("as_u64(key[offset+j])<<(j*8)", "as_u64(key[offset+j])<<(j*7)"),
    "modal_order": ("if i<n:\n\t\tlet erased", "if i>n:\n\t\tlet erased"),
    "prepend": ("if at<size:", "if at>size:"),
    "overload": ("mode==2 and as_u32(rows.at(start))", "mode==1 and as_u32(rows.at(start))"),
    "keep": ("if not cp_session_selected", "if cp_session_selected"),
    "journal": ("args:, at: s.journal_end", "args:, at: 0"),
    "geometry": ("if msg[0]!=0 or msg[1]!=0", "if msg[0]!=0 and msg[1]!=0"),
    "drop_prior": ("while drained.len>result:", "while drained.len>result+1:"),
    "retry": ("while drained.len>mark: drained.pop()\n\t\t\t\t\treturn 6", "while drained.len>0: drained.pop()\n\t\t\t\t\treturn 6"),
    "refusal": ("\t\t\twhile rows.len>size:", "\t\t\twhile rows.len>0:"),
    "mount_gate": ("if s.mounted:\n\t\t\tif not cp_session_insert", "if not s.mounted:\n\t\t\tif not cp_session_insert"),
    "offset": ("pos+start+i", "pos+i"),
})

EDITS.update({
    "sample_rollback": ("if msg[1]!=0: s.clock=s.sample", "if msg[1]==0: s.clock=s.sample"),
    "sample_backwards": ("now>=f64_from_bits(s.clock)", "now<=f64_from_bits(s.clock)"),
    "sample_limit": ("and now<=9007199254740991.0:\n\t\t\ts.sample", "and now<9007199254740991.0:\n\t\t\ts.sample"),
})

EDITS.update({
    "unknown": ("if action>=total:", "if action>total:"),
    "arity": ("if actual!=expected:", "if actual>expected:"),
    "snapshot": ("value=cp_session_snapshot(roots.at(as_u32(arg)))", "value=roots.at(as_u32(arg)).value"),
    "declared": ("if not declared:\n\t\t\t\t\tmsg[0]=as_u64(pc)", "if false:\n\t\t\t\t\tmsg[0]=as_u64(pc)"),
    "pc": ("(action<<32)|as_u64(pc)", "(action<<32)|as_u64(frame.next)"),
    "literal": ("steps: steps.as_slice(), arg:)", "steps: steps.as_slice(), arg: 0)"),
    "direct": ("slot.pending=value", "slot.pending=0"),
    "clear": ("slot.has_pending=false", "slot.has_pending=true"),
    "signed_zero": ("f64_from_bits(slot.candidate)!=f64_from_bits(slot.value)", "slot.candidate!=slot.value"),
    "validate_write": ("if not cp_session_finite(value):\n\t\t\t\tmsg[0]=as_u64(id)", "if false:\n\t\t\t\tmsg[0]=as_u64(id)"),
    "reserve": ("if msg[0]==0: return 7", "if msg[0]==0: return 6"),
    "bound_limit": ("if w==0 or h==0:", "if w<=1 or h<=1:"),
    "bound_overflow": ("if w>2147483647 or h>2147483647:", "if w>2147483647:"),
    "bound_height": ("if w==0 or h==0:", "if w==0:"),
    "bound_noop": ("or next==msg[6]", "or next==0"),
    "bound_group": ("if group==0 or msg[1]==0:", "if msg[1]==0:"),
    "bound_reserve": ("if msg[5]==0: return 7", "if msg[5]==0: return 6"),
})


EDITS.update({
    "drain_boundary": ("edit drained: walk, first:, key:", "edit drained: walk, first: 0, key:"),
    "modal_boundary": ("s.modal_end=rows.len-commands", "s.modal_end=rows.len"),
    "journal_boundary": ("s.modal_end+=width", "s.modal_end+=0"),
})

EDITS.update({
    "param_index": ("value=args[as_u32(arg)]", "value=args[0]"),
    "local": ("if op>=37 and op<=39:", "if op>=38 and op<=39:"),
    "jump": ("and op!=29 and op!=30", "and op!=29"),
    "math": ("if not extra and op>1 and (op<15", "if not extra and op>1 and (op<16"),
    "nonfinite_pc": ("invalid=arg", "return 10"),
    "store_limit": ("if written>=intents.len/3", "if written+1>=intents.len/3"),
    "store_pc": ("intents[3*written+2]=slot.last_pc", "intents[3*written+2]=0"),
    "step_limit": ("as_u32(lowered>>32)==CE_SPACE: return 6", "as_u32(lowered>>32)==CE_SPACE: return 8"),
})

EDITS.update({
    "derive_input": ("value=roots.at(as_u32(arg)).candidate", "value=roots.at(as_u32(arg)).value"),
    "derive_reject": ("if not cp_session_finite(result):", "if false:"),
    "derive_commit": ("if derived!=0: return derived", "if derived!=0: return 0"),
    "derive_atomic": ("if mode==CP_ACTION_STAGE: return 0", "if mode==CP_ACTION_STAGE: return cp_session_publish(edit roots:, report: false, edit msg:)"),
})

EDITS.update({
    "derive_stack": ("if frame.sp!=1: return 12", "if frame.sp==0: return 12"),
    "root_bound": ("if arg>=as_u64(roots.len): return 8", "if arg>=as_u64(roots.len): return 12"),
})

EDITS.update({
    "lines_collision": ("and text.eq_at(prior,line)", "and true"),
    "lines_order": ("chosen.push(i)", "chosen.push(0)"),
    "lines_utf8": ("if base_validate(text.tail(start).take(width))!=as_u64(width): return 8", "if false: return 8"),
    "lines_tail": ("if start!=text.len: return 8", "if false: return 8"),
    "lines_space": ("if n>ids.len:", "if n>=ids.len:"),
    "lines_credit": ("if msg[0]==0:\n\t\treturn 7", "if false:\n\t\treturn 7"),
    "lines_suffix": ("s.modal_end=s.modal_end+width", "s.modal_end=width"),
    "lines_rollback": ("at: s.journal_end, width:): return 6", "at: s.journal_end, width:): return 0"),
})

EDITS.update({
    "frames_order": ("base_compare(a: before, b: id)>=0", "base_compare(a: before, b: id)>0"),
    "frames_utf8": ("if base_validate(id)!=as_u64(width):", "if false:"),
    "frames_tail": ("if first!=keys.len: return 8", "if false: return 8"),
    "frames_size": ("args.len%5!=0", "args.len%5==0"),
    "frames_grow": ("at: old, width: end-old): return 6", "at: old, width: end-old): return 0"),
    "frames_shrink": ("let word=rows.at(old+i)", "let word=rows.at(end+i)"),
    "frames_coordinates": ("msg[i]=rows.at(coords+i)", "msg[i]=rows.at(coords)"),
    "frames_missing": ("if s.frame_end==0: return 0", "if s.frame_end==0: return 8"),
    "frames_key": ("if n<key.len: return -1", "if n<key.len: return 0"),
    "frames_argument": ("if msg[1]==0: return 15", "if msg[1]==0: return 16"),
    "frames_capability": ("if msg[0]>1: return 16", "if msg[0]>1: return 15"),
})

EDITS["queue_offset_limit"] = ("if offset<as_u64(width):", "if true:")
EDITS["frames_limit"] = ("return size<=0xffffffff-as_u64(suffix)", "return true")
EDITS["frames_exact"] = ("return size<=0xffffffff-as_u64(suffix)", "return size<0xffffffff-as_u64(suffix)")

EDITS.update({
    "callback_short": ("if ids.len<answers.len:", "if ids.len<=answers.len:"),
    "callback_answer": ("if answers[i]>1:", "if answers[i]>2:"),
    "callback_count": ("if positions.len!=answers.len:", "if false:"),
    "callback_selected": ("if answers[i]==1:", "if answers[i]==0:"),
    "callback_order": ("positions.at(taken.at(j))", "positions.at(j)"),
    "callback_kept": ("positions.at(kept.at(j))", "positions.at(j)"),
    "callback_rollback": ("while drained.len>mark: drained.pop()\n\t\t\t\treturn 6", "while drained.len>0: drained.pop()\n\t\t\t\treturn 6"),
    "callback_indices": ("ids[n+j]=id", "ids[n+j]=j"),
})

EDITS.update({
    "pending_mode": ("if n>0 and not roots.at(0).sparse:", "if false:"),
    "pending_limit": ("if msg[0]>0xffffffff: return 8\n\tlet id=as_u32(msg[0])", "if false: return 8\n\tlet id=as_u32(msg[0])"),
    "pending_match": ("if roots.at(pos).id==id:", "if roots.at(pos).id!=id:"),
    "pending_read": ("msg[1]=found.pending", "msg[1]=roots.at(0).pending"),
    "pending_write": ("if pos<n: roots[pos]=next", "if pos<n: roots[0]=next"),
    "pending_clear": ("if op==32: row.has_pending=false", "if op==32: row.has_pending=true"),
    "pending_full": ("if not roots.push(next): return 6", "if not roots.push(next): return 0"),
})

EDITS.update({
    "names_owner": ("mounted and (row>>32)==0", "mounted"),
    "names_first": ("and found==0xffffffff and size==width", "and size==width"),
    "names_exact": ("and size==width:", "and size>=width:"),
    "names_tag": ("or (row>>32)>1:", "or (row>>32)>2:"),
    "names_bytes": ("if text.eq_at(first,query):", "if true:"),
    "names_mounted": ("if mounted and (row>>32)==0", "if (row>>32)==0"),
})

EDITS.update({
    "timer_armed": ("if armed==0 or not cp_clocks_finite(deadline):", "if not cp_clocks_finite(deadline):"),
    "timer_time": ("not cp_clocks_finite(deadline)", "false"),
    "timer_skip": ("if n>=skip and n-skip<as_u64((msg.len-1)/2):", "if n>skip and n-skip<as_u64((msg.len-1)/2):"),
    "timer_page": ("msg[at]=as_u64(index)", "msg[at]=n"),
    "timer_gate": ("let gate=(raw&256)!=0", "let gate=false"),
    "timer_flags": ("let flags=raw&255", "let flags=0"),
})

EDITS.update({
    "change_present": ("s.has_change=msg[0]!=0", "s.has_change=true"),
    "change_bits": ("s.change=msg[1]", "s.change=0"),
    "change_read": ("msg[1]=s.change", "msg[1]=s.clock"),
    "change_inherit": ("inherited: s.has_change", "inherited: false"),
    "change_key": ("bits=facts[at+1]", "bits=0"),
    "change_malformed": ("if facts.len%2!=0:", "if facts.len%2>1:"),
})

EDITS.update({
    "site_action": ("next.last_pc=(msg[1]<<32)|msg[2]", "next.last_pc=msg[2]"),
    "site_update": ("next.has_pc=true", "next.has_pc=false"),
    "site_overwrite": ("next.last_pc=(msg[1]<<32)|msg[2]", "if next.last_pc==0: next.last_pc=(msg[1]<<32)|msg[2]"),
    "site_clear": ("else: row.has_pc=false", "else: row.has_pc=true"),
    "site_compact": ("if row.has_pc or row.has_pending:", "if row.has_pc and row.has_pending:"),
    "site_index": ("msg[2]=found.candidate", "msg[2]=as_u64(pos)"),
    "site_max": ("if msg[1]>0xffffffff or msg[2]>0xffffffff:", "if msg[1]>0xffffffff:"),
    "site_dense": ("row.last_pc=0xffffffffffffffff", "row.last_pc=0"),
})

EDITS.update({
    "reset_next": ("if next<=previous: return false", "if next<previous: return false"),
    "reset_visit": ("if visits[i]<previous: return false", "if visits[i]<=previous: return false"),
    "reset_tab": ("if visits[i]<previous: return false", "if visits[0]<previous: return false"),
    "reset_clear": ("s.did_reset=false", "s.did_reset=true"),
    "reset_publish": ("else: s.did_reset=msg[0]!=0", "else: s.did_reset=false"),
    "dialog_policy": ("if not s.validate_dialogs: return 0", "if s.validate_dialogs: return 0"),
    "dialog_empty": ("close and arity>0", "close and arity>=0"),
    "dialog_bad": ("if arity==0 or target==1: return 17", "if arity==0: return 17"),
    "dialog_query": ("if target==0: msg[0]=1", "if target==0: msg[0]=0"),
})

EDITS.update({
    "batch_end": ("if offset!=names.len: return 8", "if offset>names.len: return 8"),
    "batch_utf8": ("if base_validate(name)!=as_u64(size): return 8\n\t\ttotal+=", "if size>names.len: return 8\n\t\ttotal+="),
    "batch_step": ("start+=width\n\t\ti+=argc", "start+=0\n\t\ti+=argc"),
    "batch_new": ("if msg[0]==1: at=rows.len", "if msg[0]==0: at=rows.len"),
    "batch_take": ("msg[1+i]=as_u64(taken.at(i))", "msg[1+i]=as_u64(i)"),
    "batch_keep": ("msg[1+count+i]=as_u64(kept.at(i))", "msg[1+count+i]=as_u64(i)"),
    "batch_capacity": ("if order and positions.len>=msg.len:", "if order and positions.len>msg.len:"),
})

EDITS.update({
    "lines_reserve": ("needed+=1+as_u64(cp_session_words(as_u32(lengths[i])))", "needed+=as_u64(cp_session_words(as_u32(lengths[i])))"),
    "lines_restore_width": ("while rows.len>mark: rows.pop()\n\tmsg[0]=needed", "if rows.len<mark: rows.pop()\n\tmsg[0]=needed"),
    "lines_offset": ("rows.at(s.frame_end+offset+i)", "rows.at(s.frame_end+i)"),
    "lines_limit": ("if msg[0]>as_u64(total): return 8", "if msg[0]>=as_u64(total): return 8"),
    "lines_page": ("var n=total-offset\n\tif n>=msg.len: n=msg.len-1", "var n=total-offset\n\tif n>=msg.len: n=0"),
})

EDITS.update({
    "resource_pending": ("if not pending:\n\t\tmsg[0]=1", "if pending:\n\t\tmsg[0]=1"),
    "resource_failed": ("if not mounted or msg[1]!=0: return 0", "if not mounted: return 0"),
    "resource_number": ("f64_from_bits(msg[3])!=f64_from_bits(msg[4])", "msg[3]!=msg[4]"),
    "resource_text": ("or not text.eq_at(split,value)", "or false"),
    "resource_scalar": ("if base_validate(value)!=as_u64(split)", "if false"),
    "resource_other": ("if equal==1: return 0", "if equal!=1: return 0"),
    "resource_bool": ("if msg[3]!=msg[4]: msg[0]=1", "if msg[3]==msg[4]: msg[0]=1"),
})

EDITS.update({
    "page_priority": ("if head:\n\t\tmsg[0]=1", "if head and msg[3]==0:\n\t\tmsg[0]=1"),
    "page_link": ("if msg[1]!=0 and msg[2]!=0 and msg[3]!=0 and msg[4]==0", "if msg[2]!=0 and msg[3]!=0 and msg[4]==0"),
    "page_declaration": ("msg[2]!=0 and msg[3]!=0 and msg[4]==0: msg[0]=2", "msg[3]!=0 and msg[4]==0: msg[0]=2"),
    "page_snapshot": (" and msg[4]==0: msg[0]=2", ": msg[0]=2"),
    "page_tail": ("and msg[3]!=0 and msg[4]==0: msg[0]=2", "and msg[4]==0: msg[0]=2"),
    "page_malformed": ("for i in 0..<5:\n\t\tif msg[i]>1: return 8", "for i in 0..<4:\n\t\tif msg[i]>1: return 8"),
})

EDITS.update({
    "live_book": ("if msg[2]==1: msg[0]=2", "if msg[2]==0: msg[0]=2"),
    "live_target": ("if kind!=1: return 8", "if kind!=1: return 0"),
    "live_armed": ("if msg[4]==0: return 0\n\tvar slot", "if msg[4]==1: return 0\n\tvar slot"),
    "live_flags": ("if flags>31 or msg[4]>1 or msg[5]>1", "if flags>32 or msg[4]>1 or msg[5]>1"),
    "live_guard": ("if not mounted or kind==0: return 0", "if kind==0: return 0"),
    "live_rearm": ("slot[6]=msg[5]", "slot[6]=0"),
    "live_phase": ("nominal: f64_from_bits(msg[7]), done:", "nominal: f64_from_bits(msg[8]), done:"),
    "live_cutoff": ("cutoff: f64_from_bits(msg[9]), edit slot:", "cutoff: f64_from_bits(msg[8]), edit slot:"),
    "live_timer": ("slot[3]=msg[6]", "slot[3]=0"),
})

EDITS.update({
    "site_occurrence": ("var chosen=occurrence", "var chosen=fixed"),
    "site_declaration": ("chosen==0 and mode==0: chosen=declaration", "chosen==0 and mode==1: chosen=declaration"),
    "site_handler": ("chosen==0 and mode==3: chosen=declaration", "chosen==0 and mode==2: chosen=declaration"),
    "site_live": ("mode==2 and chosen!=0", "mode==2 and chosen==0"),
    "site_role": ("else if repeated!=0:", "else if repeated==0:"),
    "site_time": ("else if live!=0: source=3", "else if live!=0: source=0"),
    "site_shown": ("var shown=live", "var shown: u64=0"),
    "site_span": ("first+as_u64(events.len)>0x100000000", "first+as_u64(events.len)>=0x100000000"),
    "site_event": ("if result>=2: msg[0]=result-1", "if result>=2: msg[0]=result"),
})

EDITS.update({
    "payload_pointer": ("kind>=40 and kind<=42", "kind>40 and kind<=42"),
    "payload_up": ("kind>=40 and kind<=42", "(kind==40 or kind==42)"),
    "payload_full": ("and bound>=declared: take=0", "and bound>declared: take=0"),
    "payload_control": ("if declared>bound:", "if declared>=bound:"),
    "payload_record": ("if declared-bound>1: take=2", "if declared-bound>2: take=2"),
    "payload_pair": ("if offered!=3 or kind!=17", "if offered!=3 and kind!=17"),
    "payload_reorder": ("and declared-bound>2: take=3", "and declared-bound>3: take=3"),
    "payload_limit": ("kind>255 or declared>0xffffffff", "kind>255 or declared>=0xffffffff"),
})

EDITS.update({
    "canonical_header": ("bits: 0x31435845", "bits: 0x31435844"),
    "canonical_clock": ("bits: s.clock, width: 8", "bits: settled, width: 8"),
    "canonical_flat": ("msg[0]=cursor+1", "msg[0]=cursor"),
    "canonical_mount": ("bits: settled, width: 8", "bits: s.clock, width: 8"),
    "canonical_router": ("if router!=as_u64(i)+1", "if router!=as_u64(i)"),
    "canonical_omit": ("i!=0 or (flags&2)==0", "i==0 or (flags&2)==0"),
    "canonical_opaque": ("msg[2]=flags&1", "msg[2]=flags&2"),
    "canonical_quadratic": ("msg[1]=count+count*count", "msg[1]=count*count"),
    "canonical_empty": ("if count==0: msg[1]=1", "if count==0: msg[1]=0"),
    "canonical_offset": ("if at>=skip:", "if at>skip:"),
    "canonical_row": ("bits: as_u64(stop-start), width: 8", "bits: as_u64(stop), width: 8"),
    "canonical_bytes": ("bits: as_u64(bytes[j]), width: 1", "bits: as_u64(bytes[start]), width: 1"),
})

EDITS.update({
    "tail_pairs": ("msg.len<3 or timers.len%2!=0", "msg.len<3 or timers.len%2==0"),
    "tail_flag": ("if timers[2*t]>1", "if timers[2*t]>2"),
    "tail_modals": ("cursor: 0, bits: n, width: 8", "cursor: 0, bits: n+1, width: 8"),
    "tail_length": ("bits: size, width: 8", "bits: size+1, width: 8"),
    "tail_word": ("bits: rows.at(at), width:", "bits: rows.at(at-1), width:"),
    "tail_count": ("bits: as_u64(count), width: 8", "bits: as_u64(count), width: 4"),
    "tail_armed": ("bits: armed, width: 1", "bits: armed^1, width: 1"),
    "tail_deadline": ("bits: timers[2*t+1], width: 8", "bits: timers[2*t], width: 8"),
})

EDITS.update({
    "route_ids": ("if mapped==rank:", "if mapped!=rank:"),
    "route_alias": ("==id: return as_u32(item)-1", "==id: return as_u32(item)"),
    "route_selection": ("bits: as_u64(text[pos+i]), width: 1", "bits: as_u64(text[pos]), width: 1"),
    "route_width": ("bits: as_u64(width), width: 8", "bits: as_u64(width), width: 4"),
    "route_raw": ("if raw: cursor=", "if not raw: cursor="),
    "route_epoch": ("if raw: cursor=cp_session_emit(edit dst: msg, skip:, cursor:, bits: facts[0], width: 8", "if raw: cursor=cp_session_emit(edit dst: msg, skip:, cursor:, bits: facts[1], width: 8"),
    "route_tabs": ("bits: facts[2], width: 8", "bits: facts[1], width: 8"),
    "route_depth": ("bits: count, width: 8)\n\t\tfor visit", "bits: count+1, width: 8)\n\t\tfor visit"),
    "route_mapped": ("bits: as_u64(mapped), width: 8", "bits: facts[at], width: 8"),
    "route_map": ("msg[3+as_u32(dest)]=facts[at]", "msg[3+as_u32(dest)]=as_u64(mapped)"),
    "route_page": ("let dest=as_u64(rank)-offset", "let dest=as_u64(rank)"),
    "route_trailing": ("if at!=facts.len or pos!=text.len", "if at!=facts.len and pos!=text.len"),
})

EDITS.update({
    "scene_order": ("children[children.len-1-i]", "children[i]"),
    "scene_slot": ("msg[0]!=walk.at(n-1)", "msg[0]!=walk.at(n-2)"),
    "scene_missing": ("var site: u64=0xffffffff", "var site: u64=0"),
    "scene_site": ("if msg[1]!=0: site=msg[1]-1", "if msg[1]!=0: site=msg[1]"),
    "scene_level": ("base: n-2, depth: depth+1", "base: n-2, depth: depth"),
    "scene_depth": ("bits: depth, width: 4", "bits: depth+1, width: 4"),
    "scene_peek": ("let peek=msg[3]!=0", "let peek=msg[3]==0"),
    "scene_empty": ("if text.len==0:\n\t\t\tcursor+=1", "if text.len==0:\n\t\t\tcursor+=2"),
    "scene_work": ("if not peek: msg[0]=2", "if not peek: msg[0]=0"),
    "scene_reread": ("msg[1]=walk.at(walk.len-1)", "msg[1]=walk.at(walk.len-2)"),
    "scene_span": ("msg[1]>0x100000000 or msg[3]>1", "msg[1]>0x100000000 or msg[3]>2"),
})

EDITS.update({
    "cells_present": ("msg[0]=1\n\t\treturn 0\n\tif facts.len<2", "msg[0]=0\n\t\treturn 0\n\tif facts.len<2"),
    "cells_omit": ("if not omit and facts[at]==0", "if facts[at]==0"),
    "cells_page": ("if not omit and facts[at]==0", "if not omit"),
    "cells_span": ("if facts[i]<=end or facts[i]>as_u64(bytes.len)", "if facts[i]<end or facts[i]>as_u64(bytes.len)"),
    "cells_flag": ("bytes[pos+1]==1: flag=1", "bytes[pos+1]==0: flag=1"),
    "cells_part": ("bits: flag, width: 1", "bits: flag, width: 2"),
    "cells_mutation": ("bits: facts[1], width: 8", "bits: facts[0], width: 8"),
    "cells_pending": ("bytes[pos+1]==1: pending=1", "bytes[pos+1]==0: pending=1"),
    "cells_failure": ("if bytes[stop]==5: failed=1", "if bytes[stop]==4: failed=1"),
    "cells_work": ("msg[1]=facts[0]+facts[1]", "msg[1]=facts[0]"),
})

EDITS.update({
    "chain_empty": ("if end-start<2: return 0", "if end-start<1: return 0"),
    "chain_decimal": ("if id>0xffffffff: return 0", "if id>=0xffffffff: return 0"),
    "chain_digits": ("if data[i]<48 or data[i]>57: return 0", "if data[i]<48 or data[i]>97: return 0"),
    "chain_kind": ("(entry>>32)==117", "(entry>>32)==116"),
    "chain_slot": ("(entry>>32)==115", "(entry>>32)==116"),
    "chain_pop": ("if defs[top+1]==target: break", "if defs[top+1]!=target: break"),
    "chain_first": ("let target=defs[first+id]", "let target=defs[first+id-1]"),
    "chain_page": ("chain.at(offset+i)", "chain.at(i)"),
    "chain_stack": ("if top>=first-1: return 8", "if top>=first-1: return 0"),
})

EDITS.update({
    "failure_new_saved": ("if hit: return true", "if hit: return false"),
    "failure_new_index": ("if wanted!=index: return false", "if wanted!=index: return true"),
    "failure_new_head": ("event==2 or event==9", "event==0 or event==9"),
    "failure_new_message": ("event==2 or event==9", "event==2 or event==8"),
    "failure_new_tail": ("event==7 or event==8", "event==6 or event==8"),
    "failure_new_more": ("event==7 or event==8", "event==7 or event==9"),
    "failure_new_pending": ("event==11 or event==12", "event==10 or event==12"),
    "failure_new_record": ("event==11 or event==12", "event==11 or event==10"),
    "failure_new_kind": ("target==3 and (event==11", "target==1 and (event==11"),
})

EDITS.update({
    "prop_new_stride": ("if ranges.len%4!=0", "if ranges.len%4==0"),
    "prop_new_first": ("if as_u64(derive)<first", "if as_u64(derive)<=first"),
    "prop_new_offset": ("let offset=as_u64(derive)-first", "let offset=as_u64(derive)-first+1"),
    "prop_new_length": ("offset>=ranges[end+1]", "offset>ranges[end+1]"),
    "prop_new_arg": ("offset>=ranges[end+3]", "offset>ranges[end+3]"),
    "prop_new_limit": ("ranges[end+2]>0xffffffff-offset", "ranges[end+2]>=0xffffffff-offset"),
    "prop_new_id": ("(ranges[end+2]+offset)", "(ranges[end+2])"),
    "prop_new_context": ("as_u64(end/4+1)<<32", "as_u64(end/4)<<32"),
})

EDITS.update({
    "enter_new_depth": ("depth>=64: return 1", "depth>=63: return 1"),
    "enter_new_presence": ("if not present: return 2", "if present: return 2"),
    "enter_new_iteration": ("remaining==0: return 3", "remaining<=1: return 3"),
    "enter_new_priority": ("depth>=64: return 1", "depth>=64 and present: return 1"),
    "enter_new_nested": ("as_u64(depth+1)<<32", "as_u64(depth)<<32"),
    "enter_new_charge": ("|as_u64(remaining-1)", "|as_u64(remaining)"),
})

EDITS.update({
    "walk_new_order": ("if arm!=0:\n\t\tmsg[0]=3", "if arm!=0 and parent==0:\n\t\tmsg[0]=3"),
    "walk_new_prop": ("msg[6]==msg[8] and msg[7]==msg[9]", "msg[6]==msg[8] or msg[7]==msg[9]"),
    "walk_new_label": ("msg[7]==msg[9]", "msg[7]!=msg[9]"),
    "walk_new_empty": ("if count>kind:", "if count>=kind:"),
    "walk_new_next": ("msg[1]=id+kind", "msg[1]=id"),
    "walk_new_count": ("msg[3]=count-kind", "msg[3]=count"),
    "walk_new_parent": ("msg[1]=parent-1", "msg[1]=parent"),
    "walk_new_arm": ("msg[1]=arm-1", "msg[1]=arm"),
    "walk_new_slot": ("msg[1]=depth-1", "msg[1]=depth"),
    "walk_new_pop": ("msg[2]=depth-1", "msg[2]=depth"),
    "walk_new_empty_use": ("if depth==0: return 0", "if depth==0: return 8"),
    "walk_new_subject": ("msg[6]=1\n\telse:\n\t\tmsg[6]=0", "msg[6]=0\n\telse:\n\t\tmsg[6]=0"),
})

EDITS.update({
    "order_new_slot": ("walk.at(size-1)!=msg[0]", "as_u32(walk.at(size-1))!=as_u32(msg[0])"),
    "order_new_depth": ("depth: level+1, children:", "depth: level, children:"),
    "order_new_read": ("msg[2]=level", "msg[2]=level+1"),
    "order_new_last": ("if size-bottom<2 or walk.at(size-1)", "if size-bottom<=2 or walk.at(size-1)"),
    "order_new_finish": ("msg[0]=0\n\t\tmsg[2]=level", "msg[0]=1\n\t\tmsg[2]=level"),
})

EDITS.update({
    "compact_slide": ("walk[j-2]=saved", "walk[j-2]=0"),
    "compact_attach": ("s.anchor_end=n+2", "s.anchor_end=n"),
    "compact_start": ("base: bottom, depth: 0", "base: 0, depth: 0"),
    "compact_limit": ("if walk.len!=bottom:", "if walk.len!=0:"),
    "compact_guard": ("if n-bottom<2", "if n<2"),
    "compact_order": ("if size-bottom<2", "if size<2"),
})

EDITS.update({
    "argument_new_capture": ("name.len>0 and name[0]==64", "name.len>0 and name[0]==63"),
    "argument_new_unit": ("tag==3: value[at]=4", "tag==3: value[at]=3"),
    "argument_new_none": ("tag==4: value[at]=3", "tag==4: value[at]=4"),
    "argument_new_some": ("else if tag!=5:", "else if tag!=4:"),
    "argument_new_list": ("tag==6: value[at]=14", "tag==6: value[at]=13"),
    "argument_new_record": ("else: value[at]=13", "else: value[at]=14"),
    "argument_new_enum": ("ce_check_value(s: value, ty:, capture:", "ce_check_value(s: value, ty: 0, capture:"),
    "argument_new_text": ("if count>value.len-pos: return 1", "if count>=value.len-pos: return 1"),
})

EDITS.update({
    "canvas_new_type": ("if msg[1]!=10 or msg[2]==0", "if false or msg[2]==0"),
    "canvas_new_presence": ("msg[2]==0 or not matched", "false or not matched"),
    "canvas_new_drawer": ("let matched=msg[0]!=0xffffffff", "let matched=true"),
    "canvas_new_cancel": ("if reply==2: return 0", "if reply==1: return 0"),
    "canvas_new_range": ("if next>=count: return 8", "if next>count: return 8"),
    "canvas_new_mode": ("if next<count: msg[0]=1+state", "if next<count: msg[0]=1"),
    "canvas_new_end": ("if next<count: msg[0]=1+state", "if next<=count: msg[0]=1+state"),
})

EDITS.update({
    "window_new_bit": ("changed: true, old:, next:", "changed: false, old:, next:"),
    "window_new_flip": ("if cd_host_reads_window(source:", "if not cd_host_reads_window(source:"),
    "window_new_resume": ("msg[0]=as_u64(row)\n\t\t\t\tbreak", "msg[0]=as_u64(row+1)\n\t\t\t\tbreak"),
    "window_new_index": ("msg[used]=as_u64(row)", "msg[used]=as_u64(row+1)"),
    "window_new_count": ("msg[1]=as_u64(used-2)", "msg[1]=as_u64(used-1)"),
    "window_new_full": ("if used==msg.len:", "if used+1==msg.len:"),
})

EDITS.update({
    "terminal_new_owner": ("included and not plan_runner_owned_source(name)", "included and plan_runner_owned_source(name)"),
    "terminal_new_unlinked": ("if data and included", "if true and included"),
    "terminal_new_names": ("let included=ends.len==0 or msg[0]!=0xffffffff", "let included=ends.len==0"),
    "terminal_new_empty": ("let included=ends.len==0 or msg[0]!=0xffffffff", "let included=msg[0]!=0xffffffff"),
})

EDITS.update({
    "refuse_new_text": ("if use_case==1 or status==CE_WORDS", "if false or status==CE_WORDS"),
    "refuse_new_limits": ("if status==3: return 0\n\tif use_case", "if status==3: return 3\n\tif use_case"),
    "refuse_new_nonfinite": ("if use_case==3 and status!=0", "if use_case>=2 and status!=0"),
    "refuse_new_wrong": ("if use_case==3 and status!=0: return 4", "if use_case==3 and status!=0: return 1"),
    "refuse_new_stack": ("if use_case==1 or status==CE_WORDS", "if use_case==1"),
})

EDITS.update({
    "refuse_new_prefix": ("if code!=0 and code!=3: return i+1", "if code!=0 and code!=3: return i"),
    "refuse_new_valid": ("if status==0: return n\n\tvar pos", "if status==0: return 0\n\tvar pos"),
    "refuse_new_clear": ("stack[0]=visited", "stack[0]=0"),
})

EDITS.update({
    "fold_new_last": ("ids[order[i+1]]==id: continue", "ids[order[i+1]]!=id: continue"),
    "fold_new_id": ("order[kept]=at", "order[kept]=i"),
    "fold_new_route": ("if as_u64(id)+1==router:", "if as_u64(id)==router:"),
    "fold_new_high": ("route=as_u64(kept)", "route=as_u64(kept-1)"),
    "fold_new_limit": ("router>0x100000000 or not base_sort32", "router>=0x100000000 or not base_sort32"),
})

EDITS.update({
    "spend_new_live": ("if verdict==2: return 0", "if verdict==2: return 3"),
    "spend_new_refuse": ("if verdict==1: return 3", "if verdict==1: return 2"),
    "spend_new_landed": ("if failed and not landed: return 2", "if failed: return 2"),
    "spend_new_success": ("if failed and not landed: return 2", "if not landed: return 2"),
    "spend_new_bad": ("if verdict>2: return 8", "if verdict>3: return 8"),
})

EDITS.update({
    "gate_new_kind": ("if not derive: return false", "if not derive: return true"),
    "gate_new_router": ("router<=0xffffffff and slot==router", "router<0xffffffff and slot==router"),
    "gate_new_hold": ("hold<=0xffffffff and slot==hold", "hold<=0xffffffff and slot!=hold"),
    "gate_new_refuse": ("if kind==0: return 1\n\tif kind==1:", "if kind==0: return 0\n\tif kind==1:"),
    "gate_new_set": ("if slot: return 2", "if slot: return 4"),
    "gate_new_reset": ("if reset: writes=24", "if reset: writes=8"),
    "gate_new_clear": ("if slot and holding: writes+=4", "if slot or holding: writes+=4"),
    "gate_new_admit": ("if not admitted: return 1", "if not admitted: return 8"),
})

EDITS.update({
    "intent_new_linked": ("if not linked: return 8", "if linked: return 8"),
    "intent_new_allowed": ("if not allowed or kind>3", "if kind>3"),
    "intent_new_declared": ("if slots[i]==id: return true", "if slots[i]!=id: return true"),
    "intent_new_book": ("if not book or not declared", "if not declared"),
    "intent_new_scope": ("if not root and not local: return 19", "if not root or not local: return 19"),
    "intent_new_command": ("if kind==2: return 0\n\tif not linked", "if kind==2: return 8\n\tif not linked"),
    "intent_new_merge": ("tag=ce_merge(a: tag, b:", "tag=ce_merge(a: 0, b:"),
    "intent_new_tag": ("if tags[i]>4: return 0xffffffff", "if tags[i]>5: return 0xffffffff"),
    "intent_new_group": ("resources[order[at]]==resource:", "resources[order[at]]!=resource:"),
    "intent_new_capacity": ("or output.len<resources.len", "or output.len==0"),
})

EDITS.update({
    "scalar_new_destination": ("tag>1 or heap[at]!=tag", "tag>1"),
    "scalar_new_source": ("if op==6: tag=tags[as_u32(arg)]", "if op==6: tag=0"),
    "scalar_new_param": ("else: tag=tags[roots.len+as_u32(arg)]", "else: tag=0"),
    "scalar_new_out": ("(as_u64(tag)<<32)|arg", "arg"),
    "scalar_new_bool": ("mem: mem.as_mut_slice(), value: value!=0", "mem: mem.as_mut_slice(), value: value==0"),
    "scalar_new_invalid": ("if value>1: return 8\n\t\t\t\terr=ce_push_bool", "if value>2: return 8\n\t\t\t\terr=ce_push_bool"),
})

EDITS.update({
    "read_new_local": ("if slot.local:\n\t\tif slot.owned: return 1", "if not slot.local:\n\t\tif slot.owned: return 1"),
    "read_new_owner": ("if slot.owned: return 1\n\t\treturn 19", "if slot.owned: return 2\n\t\treturn 19"),
    "read_new_scope": ("return 19\n\tif not slot.readable", "return 8\n\tif not slot.readable"),
    "read_new_missing": ("if not slot.readable: return 8", "if not slot.readable: return 2"),
    "read_new_pending": ("if slot.staged: return 4", "if slot.staged and not slot.pending: return 4"),
    "read_new_direct": ("if slot.pending: return 3", "if not slot.pending: return 3"),
    "read_new_absent": ("if alias>2: return 8", "if alias>=2: return 8"),
    "read_new_forward": ("if id>deriving and alias!=0", "if id>=deriving and alias!=0"),
    "read_new_alias": ("if id>deriving and alias!=0", "if id>deriving"),
    "read_new_link": ("if linked and alias==2: flags+=2", "if alias==2: flags+=2"),
    "read_new_combined": ("if linked and alias==2: flags+=2", "if linked and alias==2: flags=2"),
})

EDITS.update({
    'time_new_live': ('if not live: return false\n\tif tick', 'if live: return false\n\tif tick'),
    'time_new_tick': ('if tick: return true', 'if tick: return false'),
    'time_new_epoch': ('if f64_from_bits(old_epoch)!=f64_from_bits(new_epoch)', 'if old_epoch!=new_epoch'),
    'time_new_offset': ('if f64_from_bits(old_offset)!=f64_from_bits(new_offset)', 'if old_offset!=new_offset'),
    'time_new_locale': ('not old_locale.eq_at(0, new_locale)', 'false'),
    'time_new_zone': ('not old_zone.eq_at(0, new_zone)', 'false'),
    'time_new_len': ('old_locale.len!=new_locale.len or not old_locale', 'not old_locale'),
    'time_new_width': ('old_zone.len!=new_zone.len or not old_zone', 'not old_zone'),
})

EDITS.update({
    'setting_new_store': ('if attached: store=1', 'if not attached: store=1'),
    'setting_new_short': ('if size>slots.len: return 0xffffffff', 'if size>=slots.len: return 0xffffffff'),
    'setting_new_bounded': ('start(store:, phase: 1, size:, committed:', 'start(store:, phase: 1, size: slots.len, committed:'),
    'setting_new_mask': ('return flags==1\n\n// Low 32', 'return flags!=0\n\n// Low 32'),
    'setting_new_owner': ('return flags==1\n\n// Low 32', 'return flags==3\n\n// Low 32'),
    'setting_new_id': ('slots[count]=as_u64(id)', 'slots[count]=as_u64(id)&0xffff'),
    'setting_new_order': ('slots[count]=as_u64(id)', 'slots[cursor.next-1]=as_u64(id)'),
})

EDITS.update({
    'viewport_new_unit': ('return as_u32(width)/64', 'return as_u32(width)/63'),
    'viewport_new_font': ('dst[35]=h', 'dst[35]=w'),
    'viewport_new_setup': ('if env.len==34:', 'if env.len==33:'),
    'viewport_new_host': ('if points.len==2:', 'if points.len==3:'),
    'viewport_new_inset': ('dst[2+i]=core_point_value(units: units[2+i])', 'dst[2+i]=core_point_value(units: units[i])'),
    'viewport_new_category': ('dst[11]=cd_viewport_with_host_body(ios:, points: body)', 'dst[11]=cd_viewport_with_host_body(ios: false, points: body)'),
    'viewport_new_preference': ('dst[7]=prefs', 'dst[7]=0'),
    'viewport_new_size': ('sample[0]=next[0]', 'sample[0]=next[1]'),
    'viewport_new_resize': ('if next.len!=34: return 8', 'if next.len!=34: return 0'),
    'viewport_new_rollback': ('if cd_viewport_resize(edit current:, next:, host: body, edit old:): return 1', 'if cd_viewport_resize(edit current:, next:, host: body, edit old:): return 0'),
})

EDITS.update({
    'mount_new_shape': ('if msg[7]>1 or msg[9]>3:', 'if msg[7]>2 or msg[9]>3:'),
    'mount_new_page': ('if (select_mask&CP_LINKS_PAGINATED)!=0:', 'if (select_mask&CP_LINKS_PAGINATED)==0:'),
    'mount_new_readers': ('ordinal: pages, part: 4)+msg[4]', 'ordinal: pages, part: 4)+msg[3]'),
    'mount_new_capacity': ('msg[2]=first+derives+msg[5]*2', 'msg[2]=first+derives+msg[5]'),
    'mount_new_join': ('and msg[6]>1: joins=1', 'and msg[6]>0: joins=1'),
    'mount_new_schedule': ('and (select_mask&CP_LINKS_SCHEDULED)!=0:', 'and (select_mask&CP_LINKS_SCHEDULED)==0:'),
    'mount_new_late': ('if late: return 4', 'if late: return 0'),
    'mount_new_owned': ('if owned: return 1\n\tif late:', 'if owned and not late: return 1\n\tif late:'),
    'mount_new_router': ('if as_u64(slot)==router: return 3', 'if as_u64(slot)!=router: return 3'),
})

EDITS.update({
    'order_new_short': ('order.len>work.len-n: return bad', 'order.len>=work.len-n: return bad'),
    'order_new_span': ('size>pool.len-start: return bad', 'size>=pool.len-start: return bad'),
    'order_new_router': ('(id==router or id==hold)', '(id==hold)'),
    'order_new_hold': ('(id==router or id==hold)', '(id==router)'),
    'order_new_transitive': ('if wait: work[d]=1', 'if wait: work[d]=0'),
    'order_new_failure': ('op==45 or op==53 or (op>=56', 'op==45 or op==50 or op==53 or (op>=56'),
    'order_new_tail': ('op>=56 and op<=60):', 'op>=56 and op<60):'),
    'order_new_binary': ('if resources[mid]<id: lo=mid+1', 'if resources[mid]<=id: lo=mid+1'),
    'order_new_resource': ('wait=not cp_session_guard_resource', 'wait=cp_session_guard_resource'),
    'order_new_copy': ('order[before+i]=work[n+i]', 'order[before+i]=work[n]'),
})

EDITS.update({
    'numbers_limit': ('limit!=0 and total>limit', 'limit!=0 and total>=limit'),
    'numbers_advance': ('cursor[0]=start+bits.len', 'cursor[0]=bits.len'),
    'numbers_visit': ('cursor[2]=start+i+1', 'cursor[2]=i+1'),
    'numbers_finite': ('(bits[i]&CE_ABS)>=CE_INF', '(bits[i]&CE_ABS)>CE_INF'),
    'numbers_kind': ('if rows[elem*5]!=0: cursor[1]=1', 'if rows[elem*5]==0: cursor[1]=1'),
    'numbers_capture': ('use_case==0 and name.len!=0', 'use_case==1 and name.len!=0'),
    'numbers_sticky': ('if cursor[1]!=0: break', 'if cursor[1]==1: break'),
})

EDITS.update({
    'compare_raw': ('ce_equal(a: value, b: fallback, bits: false)', 'ce_equal(a: value, b: fallback, bits: true)'),
    'compare_shape': ('if equal==1: return 0', 'if equal!=0: return 0'),
    'compare_bad': ('if equal==CE_BAD: return 8', 'if equal==CE_BAD: return 1'),
    'compare_left': ('cp_session_retag(edit value:)!=0: return 8', 'cp_session_retag(edit value:)!=0: return 0'),
    'compare_right': ('cp_session_retag(edit value: fallback)!=0: return 8', 'cp_session_retag(edit value: fallback)!=0: return 0'),
})

EDITS.update({
    'parent_new_mask': ('if (selection&CP_LINKS_WINDOWS)==0:', 'if (selection&CP_LINKS_WINDOWS)!=0:'),
    'parent_new_probe': ('if node==0xffffffff: return 2', 'if node==0xffffffff: return 0'),
    'parent_new_shape': ('if node>255 or bindings.len%2!=0:', 'if node>255:'),
    'parent_new_node': ('facts[n]=node', 'facts[n]=4'),
    'parent_new_type': ('or literal[1]!=0: continue', 'or literal[1]==0: continue'),
    'parent_new_bool': ('facts[41]=as_u32(literal[2])', 'facts[41]=0'),
    'parent_new_size': ('size>pool.len-start: return 8', 'size>=pool.len-start: return 8'),
})

EDITS.update({
    'marked_short': ('while at<roots.len and n<8:', 'while at<roots.len and n<7:'),
    'marked_candidate': ('(as_u64(row.id)<<32)|row.candidate', '(as_u64(row.id)<<32)|row.pending'),
    'marked_slot': ('(as_u64(row.id)<<32)|row.candidate', 'row.candidate'),
    'marked_site': ('if not row.has_pending: continue\n\t\tif as_u64(row.id)>=limit:', 'if row.has_pc: continue\n\t\tif as_u64(row.id)>=limit:'),
    'marked_strict': ('if strict: return 8', 'if not strict: return 8'),
    'marked_skip': ('if as_u64(row.id)>=limit:', 'if as_u64(row.id)>limit:'),
    'marked_end': ('if at==roots.len: msg[0]=0xffffffffffffffff', 'if at!=roots.len: msg[0]=0xffffffffffffffff'),
})

EDITS.update({
    'forward_depth': ('if depth>=16: return 3','if depth>16: return 3'),
    'forward_missing': ('if use_key==0xffffffffffffffff: return 9','if use_key==0xffffffffffffffff: return 8'),
    'forward_skip': ('if as_u32(prop)!=as_u32(msg[5]):','if as_u32(prop)==as_u32(msg[5]):'),
    'forward_offset': ('use_id: as_u32(use_key-1)','use_id: as_u32(use_key)'),
    'forward_nth': ('let k=as_u32(prop>>32)','let k=as_u32(prop>>33)'),
    'forward_range': ('frame.action_args.start+k>=targets.rows','frame.action_args.start+k+1>=targets.rows'),
    'forward_target': ('msg[2]=as_u64(target.target)','msg[2]=as_u64(target.curried.start)'),
    'forward_prefix': ('msg[4]=as_u64(target.curried.len)','msg[4]=as_u64(target.curried.start)'),
})

EDITS.update({
    'diff_slots': ('return slot<slots','return slot<=slots'),
    'diff_length': ('if prior!=next: return 1','if prior==next: return 1'),
    'diff_atom': ('if prior==0xffffffffffffffff: return 2','if prior==0xffffffffffffffff: return 3'),
    'diff_empty': ('if prior==0: return 0','if prior==0: return 1'),
    'diff_numbers': ('f64_from_bits(before[i])!=f64_from_bits(after[i])','before[i]!=after[i]'),
    'diff_page': ('before.len>256: return 8','before.len>=256: return 8'),
    'diff_short': ('before.len!=after.len or before.len>256','before.len>after.len or before.len>256'),
})

EDITS.update({
    'open_name': ('name.len!=10 or not name.eq_at(0,b"openWindow")','name.len!=10 and not name.eq_at(0,b"openWindow")'),
    'open_fence': ('if reset and guards: return 3','if reset or guards: return 3'),
    'open_missing': ('if not supplied: return 2','if supplied: return 2'),
    'open_routed': ('if not routed: return 0','if routed: return 0'),
    'open_size': ('if arena.len<32: return 0xffffffff','if arena.len<31: return 0xffffffff'),
    'open_table': ('if plan.len<48: return 0','if plan.len<48: return 1'),
    'open_strict': ('cr_canonical(plan:, raw:, mode: 0','cr_canonical(plan:, raw:, mode: 1'),
    'open_retry': ('if arena[1]!=0: return 0xffffffff','if arena[1]!=0: return 0'),
    'open_handle': ('if arena[2]!=0 or arena[27]!=0: return 0','if arena[2]!=0 or arena[27]!=0: return 1'),
})

EDITS.update({
    'answers_order': ('if kind!=1: continue\n\t\tvar stage','if kind!=2: continue\n\t\tvar stage'),
    'answers_last': ('else if live and i+1==targets.len:', 'else if live or i+1==targets.len:'),
    'answers_page': ('stage=3\n\t\telse if live','stage=1\n\t\telse if live'),
    'answers_member': ('if (targets[i]>>32)!=2:', 'if (targets[i]>>32)==2:'),
    'answers_paged': ('(selection&CP_LINKS_PAGINATED)!=0 and data.len>0','(selection&CP_LINKS_PAGINATED)==0 and data.len>0'),
    'answers_kind': ('\t\tif kind>2: return 0xffffffff','\t\tif kind>3: return 0xffffffff'),
    'answers_live': ('(live and targets.len==0)', '(live and targets.len==1)'),
    'answers_capacity': ('if targets.len>requests.len', 'if targets.len>=requests.len'),
})

EDITS.update({
    'effects_timer': ('(selection&CP_LINKS_TIMERS)!=0 and timers!=0', '(selection&CP_LINKS_TIMERS)==0 and timers!=0'),
    'install_timer': ('timers: (selection&CP_LINKS_TIMERS)!=0', 'timers: (selection&CP_LINKS_TIMERS)==0'),
    'effects_data': ('if data and (questions!=0 or mutations)', 'if data or (questions!=0 or mutations)'),
    'effects_mutation': ('questions!=0 or mutations', 'questions!=0 and mutations'),
    'effects_split': ('if splits!=0: return 1', 'if splits==0: return 1'),
    'effects_lazy': ('if not staged and demands==0:', 'if not staged or demands==0:'),
    'effects_lookup': ('if overwritten!=2: return 0', 'if overwritten==2: return 0'),
    'effects_save': ('if bounds!=0 or saved!=0:', 'if bounds!=0 and saved!=0:'),
    'effects_live': ('commands!=0 or updates!=0 or live', 'commands!=0 or updates!=0'),
    'effects_update': ('commands!=0 or updates!=0 or live', 'commands!=0 or live'),
    'effects_command': ('commands!=0 or updates!=0 or live', 'updates!=0 or live'),
})

EDITS.update({
    'agenda_once': ('if (bits&mask)!=0: continue', 'if (bits&mask)!=0: return 8'),
    'agenda_left': ('if prior<=key: break', 'if prior>=key: break'),
    'agenda_child': ('if child+1<n and items.at(first+child+1)<items.at(first+child)', 'if child+1<n and items.at(first+child+1)>items.at(first+child)'),
    'agenda_sink': ('if last<=next: break', 'if last>=next: break'),
    'agenda_member': ('items[at]=bits^mask', 'items[at]=bits'),
    'agenda_hold': ('if (key>>32)!=phase: return 0xffffffffffffffff', 'if (key>>32)==phase: return 0xffffffffffffffff'),
    'agenda_wait': ('if items.len>first and (items.at(first)>>32)==0: return 8', 'if items.len>first and (items.at(first)>>32)==1: return 8'),
    'agenda_limit': ('if ids[i]>=count: return 8', 'if ids[i]>count: return 8'),
    'agenda_release': ('while items.len>=offset: items.pop()', 'while items.len>offset: items.pop()'),
    'agenda_resume': ('items[offset-1]=count|0x100000000', 'items[offset-1]=count'),
    'region_dup': ('if not tick or (at<n and keys[at]==clock):', 'if not tick:'),
    'region_tick': ('if not tick or (at<n and keys[at]==clock):', 'if tick or (at<n and keys[at]==clock):'),
    'region_insert': ('keys[at]=clock','keys[at]=0'),
    'region_valid': ('i!=0 and keys[i-1]>=keys[i]', 'i!=0 and keys[i-1]>keys[i]'),
    'region_probe': ('if keys[cursor]==id: return 0xffffffff', 'if keys[cursor]!=id: return 0xffffffff'),
    'region_seek': ('while cursor<keys.len and keys[cursor]<id:', 'while cursor<keys.len and keys[cursor]<=id:'),
    'region_window': ('not windows or (selection&CP_LINKS_WINDOWS)==0', 'not windows and (selection&CP_LINKS_WINDOWS)==0'),
    'region_member': ('if not data or not questions: return 1', 'if not data and not questions: return 1'),
    'region_page': ('if pages and (selection&CP_LINKS_PAGINATED)!=0: return 7', 'if pages or (selection&CP_LINKS_PAGINATED)!=0: return 7'),
    'region_outer': ('if not hit and not outer: return 0', 'if not hit or not outer: return 0'),
    'region_rows': ('if rows and program: return 1', 'if rows or program: return 1'),
    'value_request': ('msg[0]=key\n\t\t\t\tmsg[1]=as_u64(pc)', 'msg[0]=arg\n\t\t\t\tmsg[1]=as_u64(pc)'),
    'value_position': ('msg[0]=key\n\t\t\t\tmsg[1]=as_u64(pc)', 'msg[0]=key\n\t\t\t\tmsg[1]=as_u64(frame.next)'),
    'value_missing': ('if cursor==args.len:\n\t\t\t\tmsg[0]=key\n\t\t\t\tmsg[1]=as_u64(pc)', 'if cursor!=args.len:\n\t\t\t\tmsg[0]=key\n\t\t\t\tmsg[1]=as_u64(pc)'),
    'value_expected': ('if args[cursor]!=key or args[cursor+1]>as_u64(tags.len):','if args[cursor]==key or args[cursor+1]>as_u64(tags.len):'),
    'value_site': ('intents[3*written+2]=(action<<32)|frame.pc','intents[3*written+2]=frame.pc'),
    'value_offset': ('intents[3*written+1]=as_u64(used)','intents[3*written+1]=as_u64(size)'),
    'value_record': ('tag==13: value[at]=7','tag==13: value[at]=6'),
    'value_list': ('tag==14: value[at]=6','tag==14: value[at]=7'),
    'value_accumulate': ('offset=end\n\t\t\terr=ce_push(edit f: frame','offset=0\n\t\t\terr=ce_push(edit f: frame'),
    'value_constant': ('if op==2 and heap[start]!=2: return 8', 'if op==2 and heap[start]==2: return 8'),
    'value_write': ('used+=size\n\t\t\t\tintents[3*written]=arg', 'used+=size\n\t\t\t\tintents[3*written]=0'),
    'active_id': ('s.active=msg[0]+1','s.active=msg[0]'),
    'active_limit': ('if s.active!=0 or msg[0]>0xffffffff:','if s.active!=0 or msg[0]>=0xffffffff:'),
    'active_reset': ('cp_session_direct(edit roots:, op: 41, edit msg:)','cp_session_direct(edit roots:, op: 32, edit msg:)'),
    'active_stop': ('s.active=0','s.active=1'),
    'active_close': ('if s.active==0: return 8','if s.active!=0: return 8'),
    'active_ignore': ('if s.active==0:\n\t\tmsg[0]=0','if s.active==0:\n\t\tmsg[0]=1'),
    'active_pack': ('msg[1]=(id<<32)|pc','msg[1]=(pc<<32)|id'),
})

EDITS.update({
    'prefix_kind': ('kind>4 or (kind==2','kind>3 or (kind==2'),
    'prefix_bool': ('kind==2 and msg[1]>1','kind==2 and msg[1]>2'),
    'prefix_unit': ('(kind==0 or kind>=3) and msg[1]!=0','(kind==0 or kind>=4) and msg[1]!=0'),
    'prefix_width': ('if row.candidate>=limit: return 8','if row.candidate>limit: return 8'),
    'prefix_order': ('let at=1+2*as_u32(row.candidate)','let at=1+2*i'),
    'prefix_tag': ('msg[at]=(row.value<<32)|as_u64(row.id)','msg[at]=(row.value<<31)|as_u64(row.id)'),
    'prefix_data': ('msg[at+1]=row.pending','msg[at+1]=row.value'),
})

EDITS.update({
    'record_request': ('msg[0]=key\n\t\t\t\tmsg[1]=frame.pc\n\t\t\t\treturn 15','msg[0]=key\n\t\t\t\tmsg[1]=as_u64(frame.next)\n\t\t\t\treturn 15'),
    'record_type': ('if args[cursor]!=key or args[cursor+1]>0xffffffff:', 'if args[cursor]==key or args[cursor+1]>0xffffffff:'),
    'record_bound': ('or args[cursor+1]>0xffffffff: return 8', 'or args[cursor+1]>0x100000001: return 8'),
    'record_fields': ('let width=as_u32(args[cursor+1])','let width=as_u32(args[cursor])'),
    'record_value': ('count: width, t: 13)', 'count: width, t: 14)'),
})

EDITS.update({
    'loan_origin': ('if sources[i]==at: return as_u64(i)+1','if sources[i]==at: return as_u64(i)'),
    'loan_alias': ('if sources[i]==at:', 'if sources[i]<=at:'),
    'loan_made': ('msg[6+written]=cp_session_origin', 'msg[6+written]=1+cp_session_origin'),
    'pool_kind': ('msg[at]=0x500000000|as_u64(row.id)','msg[at]=0x400000000|as_u64(row.id)'),
    'pool_words': ('msg[i+1]=packed','msg[i+1]=packed>>8'),
    'pool_short': ('if words>=msg.len: return 0','if words>msg.len+16: return 0'),
    'pool_reject': ('if tag==255: return 12','if tag==255: return 8'),
    'pool_erase': ('if not plan_value_release(edit slots:, cells:, v: old): return 8','if not plan_value_release(edit slots:, cells:, v: plan_value_unit()): return 8'),
    'pool_undo': ('let released=plan_value_release(edit slots:, cells:, v: value)','let released=plan_value_release(edit slots:, cells:, v: plan_value_unit())'),
})

EDITS.update({
    'typed_release': ('while queue.len>0: queue.pop()', 'while queue.len>1: queue.pop()'),
    'typed_name': ('if size>data.len-pos: return 8\n\t\tlet name=data.tail(pos).take(size)', 'if size>=data.len-pos: return 8\n\t\tlet name=data.tail(pos).take(size)'),
    'typed_arity': ('plan_items_as_slice(slots:, v: list).len!=arity', 'plan_items_as_slice(slots:, v: list).len==arity'),
    'typed_ticket': ('fields[2]=loan','fields[2]=loan-1'),
    'typed_list': ('fields[1]=list.payload','fields[1]=0'),
    'typed_short': ('msg[0]=total\n\tmsg[1]=count', 'msg[0]=count\n\tmsg[1]=count'),
    'typed_names': ('if names: continue','if not names: continue'),
    'typed_bytes': ('msg[dst+2+i]=bits', 'msg[dst+2+i]=bits>>8'),
    'typed_header': ('(head&0xffffffff00000000)|rows.at(pos-3)', '(head&0xffffffff00000000)|rows.at(pos-2)'),
    'typed_drop': ('if not cp_session_release_values(queue: walk,', 'if cp_session_release_values(queue: walk,'),
})

EDITS.update({
    'emit_name': ('let request=0x2300000000|name','let request=0x2300000000|arg'),
    'emit_bound': ('or name>=args[cursor+1]', 'or name>args[cursor+1]'),
    'emit_key': ('if args[cursor]!=request', 'if args[cursor]==request'),
    'emit_marker': ('0x8000000000000000|arg', '0x4000000000000000|arg'),
    'emit_stack': ('if count_args>frame.sp: return 8', 'if count_args>=frame.sp: return 8'),
    'emit_list': ('count: count_args, t: 14)', 'count: count_args, t: 13)'),
})

EDITS.update({
    'batch_dialog_open': ('if not show and not close: continue','if not close: continue'),
    'batch_dialog_close': ('if not show and not close: continue','if not show: continue'),
    'batch_dialog_first': ('if data[from_id+5]!=2: continue','if data[from_id+5]==2: continue'),
    'batch_dialog_loan': ('bytes=loan-1','bytes=loan'),
    'batch_dialog_restore': ('let commit=msg[0]!=0','let commit=msg[0]==0'),
    'batch_dialog_right': ('let word=rows.at(s.modal_end+j)','let word=rows.at(j)'),
    'batch_dialog_left': ('let word=rows.at(s.modal_end+i)','let word=rows.at(i)'),
    'batch_dialog_old': ('if not next.push(rows.at(j)): return 6','if not next.push(0): return 6'),
    'batch_dialog_end': ('s.modal_end=target','s.modal_end=s.journal_end'),
})

EDITS.update({
    'delivery_anchor': ('meta.anchor_end=meta.anchor_end-prior+size','meta.anchor_end=meta.anchor_end-prior'),
    'delivery_agenda': ('meta.agenda=meta.agenda-prior+size','meta.agenda=meta.agenda-prior'),
    'delivery_rotate': ('if prior<mark and size!=0:', 'if prior>mark and size!=0:'),
    'delivery_gate': ('if s.pooled and s.drain_end!=0:', 'if s.pooled and s.drain_end==0:'),
})

EDITS.update({
    'borrowed_primitive': ('msg[3]=found.value','msg[3]=0'),
    'borrowed_pooled': ('msg[3]=found.value\n\t\t\tif cp_session_owned(found):','msg[3]=found.value\n\t\t\tif not cp_session_owned(found):'),
    'borrowed_hidden': ('msg[1]=0\n\t\t\t\tmsg[3]=5','msg[1]=found.pending\n\t\t\t\tmsg[3]=5'),
})

EDITS.update({
    'call_utf16': ('if tag==2: size=ce_length', 'if tag==14: size=ce_length'),
    'call_count': ('tag!=2 and tag!=14: return CE_BAD\n\t\tvar size=', 'tag!=2 or tag!=14: return CE_BAD\n\t\tvar size='),
    'call_suffix': ('if id==35: start=a.len-b.len','if id==34: start=a.len-b.len'),
    'call_contains': ('mem:, value: index>=0)', 'mem:, value: index>0)'),
    'call_round': ('rounded=ce_round_op(id:, raw:)', 'rounded=ce_round_op(id: 5, raw:)'),
})

EDITS.update({
    'admitted_preflight': ('if code!=0: return 5+code', 'if code==0: return 5+code'),
    'admitted_phase': ('boot.step=reply+1', 'boot.step=reply'),
    'admitted_counts': ('if reply==2: row.used=handle', 'if reply==2: row.used=row.plan'),
    'admitted_attach': ('row.settings=store', 'row.settings=0'),
    'admitted_split': ('if entry==1: return offered&1', 'if entry==1: return offered&3'),
    'admitted_kept': ('return (offered&13)|2', 'return (offered&5)|2'),
    'setting_issue': ('msg[0]=as_u64(request)\n\tmsg[1]=as_u64(cursor.slot)', 'msg[0]=0\n\tmsg[1]=as_u64(cursor.slot)'),
    'setting_decision': ('msg[2]=as_u64(decision)\n\treturn 0', 'msg[2]=0\n\treturn 0'),
})

EDITS.update({
    'image_find': ('if keys[mid]<id: first=mid+1', 'if keys[mid]<=id: first=mid+1'),
    'image_order': ('keys[i]=keys[i-1]\n\t\ti-=1', 'keys[i]=keys[i]\n\t\ti-=1'),
    'image_duplicate': ('keys[at]==id: return true', 'keys[at]==id: return false'),
    'image_space': ('if reads.size==keys.len: return false', 'if reads.size==keys.len: return true'),
    'image_source': ('source>=2 and source<=4', 'source>2 and source<=4'),
    'image_candidate': ('keys[at]==id: return at', 'keys[at]==id: return keys.len'),
    'image_miss': ('keys[at]==id: return at\n\treturn keys.len', 'keys[at]==id: return at\n\treturn 0'),
    'image_subscription': ('id:): source=5', 'id:): source=0'),
    'image_bad': ('or flags>32: return 0xffffffff', 'or flags>=32: return 0xffffffff'),
    'image_count': ('(as_u64(r.size)<<32)|as_u64(source)', '(as_u64(size)<<32)|as_u64(source)'),
    'image_scalar': ('if picked==4: return 2', 'if picked==4: return 4'),
})

EDITS.update({
    'run_provider': ('if link.provider!=0: return (as_u64(link.provider)<<32)|3', 'if link.provider!=0: return 3'),
    'run_absent': ('if site==1: return 8', 'if site==1: return 9'),
    'run_hook': ('if marked: request=cp_run_request', 'if not marked: request=cp_run_request'),
    'run_scalar': ('CpRunTarget.Scalar: return 1', 'CpRunTarget.Scalar: return 2'),
    'run_fallback': ('if request==1: call.request=cp_run_request','if request==2: call.request=cp_run_request'),
    'run_trap': ('else if reply==1: call.request=6','else if reply==1: call.request=5'),
    'run_extra': ('else if request==4: call.request=7', 'else if request==4: call.request=5'),
    'run_wrong': ('if request!=call.request or request==0','if request==0'),
    'run_bad_reply': ('if reply>2: return 0\n\tvar c=CpRunCall', 'if reply>=2: return 0\n\tvar c=CpRunCall'),
})

EDITS.update({
    'table_commit': ('let width=rows.len-base\n\tfor i in 0..<width:', 'let width=rows.len-base\n\tfor i in 0..<width-1:'),
    'table_live': ('let at=4+8*index\n\tfor i in 0..<7: dst', 'let at=4+8*index\n\tfor i in 0..<6: dst'),
    'table_staging': ('rows[3]=changes+1', 'rows[3]=changes'),
    'table_order': ('as_u64(update.index)<rows.at(2)', 'as_u64(update.index)<=rows.at(2)'),
    'table_size': ('dst[7]=as_u64(size)', 'dst[7]=0'),
    'table_payload': ('rows[at+2]=slot.payload', 'rows[at+2]=slot.tag'),
    'table_carry': ('let word=rows.at(start+j)\n\t\t\trows[target+j]=word', 'let word=rows.at(start+j)\n\t\t\trows[target+j]=word+1'),
    'table_packed': ('as_u64(key[i])<<((i%8)*8)', 'as_u64(key[i])<<((i%8)*7)'),
    'table_discard': ('rows[2]=0\n\trows[3]=0\n\treturn true', 'rows[2]=1\n\trows[3]=0\n\treturn true'),
    'table_abort': ('if op==136:\n\t\tif not cp_timer_discard(edit rows:): return 8', 'if op==136:\n\t\tlet count=cp_timer_seal(edit rows:)\n\t\tif not cp_timer_publish(edit rows:, changes: count): return 8'),
})

EDITS.update({
    'style_flag': ('enabled=(selection&CP_LINKS_BOUND_STYLE)!=0','enabled=(selection&CP_LINKS_BOUND_STYLE)==0'),
    'style_compute': ('kind!=0 and literal(code)', 'kind!=0 and not literal(code)'),
    'style_loan': ('as_u64(call.binding)<<32', 'as_u64(call.binding)<<31'),
    'style_choice': ('CpStyleTarget.Paint: call.request=2','CpStyleTarget.Paint: call.request=1'),
    'style_provider': ('if prepared: call.request=3','if not prepared: call.request=3'),
    'style_apply': ('CpStyleTarget.Ordinary: return 4','CpStyleTarget.Ordinary: return 5'),
    'style_mismatch': ('binding!=call.binding or call.request!=3','binding==call.binding or call.request!=3'),
    'style_value': ('if not present: return 11', 'if not present: return 10'),
    'style_templates': ('if display or grid: return 0','if display and grid: return 0'),
    'style_dynamic': ('if field and evaluator and state: return 2','if field and evaluator: return 2'),
})

EDITS.update({
    'mounted_windows': ('if forest: program=2', 'if forest: program=1'),
    'mounted_link': ('if member==2: return region.rows', 'if member==2: return region.links'),
    'mounted_candidate': ('region.rows=change.candidate', 'region.rows=change.live'),
    'mounted_instances': ('window!=0: return window', 'window!=0: return region.live'),
    'mounted_install': ('if change.tag==1: return region.rows!=0', 'if change.tag==1: return region.rows==0'),
    'mounted_program': ('if windows: return region.program', 'if not windows: return region.program'),
    'mounted_position': ('if positions: enabled=1', 'if not positions: enabled=1'),
    'mounted_range': ('if op>=138:', 'if op>138:'),
    'mounted_index': ('if msg[0]>=8 or msg[1]>0xffffffff', 'if msg[0]>=7 or msg[1]>0xffffffff'),
    'mounted_switch': ('if msg[0]!=0: nested=2', 'if msg[0]!=0: nested=1'),
})

EDITS.update({
    'live_clock_pending': ('if image.ready or rows.len!=0', 'if not image.ready or rows.len!=0'),
    'live_clock_meta': ('key[i]=names.at(i)\n\tmeta[0]=context.epoch_bits','key[i]=names.at(i)\n\tmeta[0]=context.offset_bits'),
    'live_clock_key': ('key[i]=names.at(i)','key[i]=0'),
    'live_clock_bytes': ('bytes[i]=data.at(i)','bytes[i]=0'),
    'live_clock_restore': ('words[i]=rows.at(i)','words[i]=0'),
    'live_clock_deadline': ('dst[0]=image.deadline','dst[0]=0'),
    'live_clock_lookup': ('if candidate==id: return rows.at(at+8)!=0','if candidate==id: return rows.at(at+8)==0'),
    'live_clock_generation': ('cp_clocks_before(a: candidate, b: id)', 'cp_clocks_before(a: id, b: candidate)'),
    'live_clock_byte_count': ('words.len!=sizes[0] or bytes.len!=sizes[1]', 'words.len!=sizes[0] and bytes.len!=sizes[1]'),
    'live_clock_reopen': ('if image.ready: return 2', 'if image.ready: return 0'),
})

EDITS.update({
    'local_refresh_merge': ('dst[2*count-1]==row.key', 'dst[2*count-1]!=row.key'),
    'local_write_slot': ('dst[2*count+1]=row.key\n\t\t\t\tdst', 'dst[2*count+1]=0\n\t\t\t\tdst'),
    'local_loan_order': ('row.next=first\n\t\t\trows[id-1]=row', 'row.next=0\n\t\t\trows[id-1]=row'),
    'local_writer_head': ('kind: 5, key: keys[0], payload: 0', 'kind: 5, key: 0, payload: 0'),
    'local_empty_loan': ('if batch.ready: return false\n\tif kind==2:', 'if not batch.ready: return false\n\tif kind==2:'),
    'local_writer_journal': ('kind: 1, key: 0, payload: i+1', 'kind: 1, key: 0, payload: i+2'),
    'local_order_capacity': ('if not base_sort64(keys:, edit p: order): return 6', 'if not base_sort64(keys:, edit p: order): return 0'),
})

EDITS.update({
    'sends_gate': ('if data and count!=0: cursor[0]=1', 'if count!=0: cursor[0]=1'),
    'sends_pc': ('cursor[3]=pc\n\t\tcursor[4]=arity', 'cursor[3]=pc&0xffffffff\n\t\tcursor[4]=arity'),
    'sends_argument': ('cursor[5]=arg+1', 'cursor[5]=arg+2'),
    'sends_nonfinite': ('if not cd_finite(s: value):', 'if cd_finite(s: value):'),
    'sends_stale': ('pc!=cursor[3] or arity!=cursor[4]', 'pc!=cursor[3] and arity!=cursor[4]'),
    'sends_request': ('cursor[0]!=as_u64(request) or cursor[2]!=at', 'cursor[0]!=as_u64(request) and cursor[2]!=at'),
})

EDITS.update({
    'writer_active': ('if cursor[5]!=0: cursor[0]=12', 'if cursor[5]==0: cursor[0]=12'),
    'writer_parameters': ('else: cursor[2]=cursor[2]+1', 'else: cursor[2]=cursor[2]+2'),
    'writer_reset': ('dst[0]=as_u64(batch.lists.did_reset)', 'dst[0]=0'),
    'writer_intents': ('(as_u64(row.kind)<<32)|as_u64(row.payload)', '(as_u64(row.kind)<<32)|as_u64(row.payload+1)'),
    'writer_timer': ('s: b"timer boot: Trap("', 's: b"timer boot: trap("'),
    'writer_boundary': ('if typed: status=2', 'if not typed: status=2'),
    'writer_role': ('let role=call[0]==6', 'let role=call[0]!=6'),
})

EDITS.update({
    'mixed_probe': ('if answer==0: return 1', 'if answer==0: return 6'),
    'mixed_empty': ('present: answer==2', 'present: answer==1'),
    'mixed_prefix': ('if graph<width: width=graph', 'if graph>width: width=graph'),
    'mixed_origin': ('if as_u64(id)>ordinary: dst[p]', 'if as_u64(id)>=ordinary: dst[p]'),
    'mixed_slot': ('key=as_u64(extra[i])', 'key=0'),
    'mixed_notes': ('n=notes\n\t\tfor i', 'n=0\n\t\tfor i'),
})

EDITS.update({
    'door_offer': ('if data: cursor[1]=offer', 'if not data: cursor[1]=offer'),
    'door_identity': ('else if answer==1: cursor[0]=11','else if answer==1: cursor[0]=10'),
    'door_reserve': ('if answer!=0: cursor[0]=13', 'if answer!=0: cursor[0]=12'),
    'door_type': ('if answer==4: cursor[0]=12','if answer==4: cursor[0]=11'),
    'door_failure': ('if cursor[1]==2: cursor[0]=5','if cursor[1]==1: cursor[0]=5'),
    'door_route': ('cursor[2]=answer+13','cursor[2]=answer+12'),
    'door_account': ('if source.len==12 and source.eq_at(0,b"exactAccount")', 'if source.len>=12 and source.eq_at(0,b"exactAccount")'),
})

EDITS.update({
    'finish_panes': ('if failed and pane:', 'if failed and not pane:'),
    'finish_specific': ('if specific: dst[n]=4', 'if not specific: dst[n]=4'),
    'finish_font': ('!=0 and font and size:', '!=0 and font:'),
    'finish_book': ('if account and book:', 'if account:'),
    'finish_reset': ('dst[n]=9+as_u32(reset)', 'dst[n]=9+as_u32(not reset)'),
    'finish_install': ('dst[n+1]=11\n\tdst[n+2]=12', 'dst[n+1]=12\n\tdst[n+2]=11'),
    'finish_store': ('if host and store:', 'if store:'),
})

EDITS.update({
    'scope_pc': ('msg[1]=id|(pc>>32)', 'msg[1]=id'),
    'scope_union': ('msg[1]=id|(pc>>32)', 'msg[1]=id^(pc>>32)'),
    'scope_param': ('index>0xffff or as_u64(index)>=count', 'index>0xffff or as_u64(index)>count'),
    'scope_middle': ('let middle=b" refused: "', 'let middle=b" refused! "'),
    'scope_size': ('if total>as_u64(dst.len): return total', 'if total>=as_u64(dst.len): return total'),
})

EDITS.update({
    'query_disabled': ('if kind<=1: cursor[0]=11','if kind<1: cursor[0]=11'),
    'query_failed': ('if reply==2: cursor[0]=12','if reply!=2: cursor[0]=12'),
    'query_book': ('else if not book: cursor[0]=8','else if book: cursor[0]=8'),
    'query_address': ('request==4 and cell>0xffffffff','request==4 and cell>=0xffffffff'),
    'query_aggregate': ('else if kind==4: cursor[0]=7','else if kind!=4: cursor[0]=7'),
    'query_trap': ('if reply==0: cursor[0]=9','if reply==0: cursor[0]=10'),
})

EDITS.update({
    'bank_compact': ('if total<=65536: return 1', 'if total<65536: return 1'),
    'bank_limit': ('if last>=0xfffffffe:', 'if last>0xfffffffe:'),
    'bank_last': ('if left>=65536: return 65536', 'if left>=65536: return 65535'),
    'bank_separator': ('key[as_u32(meta[2]-base)]!=47', 'key[as_u32(meta[2]-base)]==47'),
    'bank_copy': ('key[j]=names.at(j)', 'key[j]=names.at(0)'),
    'bank_head': ('meta[3]=span', 'meta[3]=0'),
})

EDITS.update({
    'curry_depth': ('if seq[4]==16 or arg>', 'if seq[4]==15 or arg>'),
    'curry_trap': ('seq[0]=as_u64(op)+2', 'seq[0]=as_u64(op)+1'),
    'curry_start': ('seq[1]=arg\n\t\tseq[2]=arg+value', 'seq[1]=arg+1\n\t\tseq[2]=arg+value'),
    'curry_loan': ('return start+offset+1', 'return offset+1'),
    'curry_payload': ('if index-seq[3]>=payload:', 'if index-seq[3]>payload:'),
    'curry_answer': ('op>2 or seq[1]!=arg', 'op>2 or seq[1]==arg'),
})

EDITS.update({
    'settled_duplicate': ('if found: return 0\n\tif not cp_table_insert', 'if found: return 6\n\tif not cp_table_insert'),
    'settled_copy': ('walk[pending+i]=walk.at(live+i)', 'walk[pending+i]=0'),
    'settled_reset': ('reset: msg[0]!=0, guarded: msg[1]!=0', 'reset: msg[0]==0, guarded: msg[1]!=0'),
    'settled_current': ('let candidate=op==162 or (op==163 and msg[1]!=0)', 'let candidate=op==162 or (op==163 and msg[1]==0)'),
    'settled_abort': ('accepted: msg[0]!=0, redirect_reset: false', 'accepted: msg[0]==0, redirect_reset: false'),
    'settled_bank': ('if state.right: status=cp_table_remove', 'if not state.right: status=cp_table_remove'),
})

EDITS.update({
    'table_derive_kind': ('paginated and slot>=authored: return 2', 'paginated and slot>authored: return 2'),
    'table_derive_length': ('if s.derived_count!=0: return 8', 'if s.derived_count==0: return 8'),
    'table_derive_twice': ('id>=s.derived_count or row.kind!=3', 'id>=s.derived_count or row.kind==3'),
    'table_derive_cell': ('msg[2]=row.cell', 'msg[2]=0'),
    'table_derive_next': ('if kind==1 or kind==2:\n\t\t\tmsg[1]=1', 'if kind==1:\n\t\t\tmsg[1]=1'),
    'table_derive_cursor': ('msg[0]=as_u64(i)+1\n\t\tif kind==1', 'msg[0]=0\n\t\tif kind==1'),
})

EDITS.update({
    "binding_scope": ("if target==3 and data: return 0x100000000", "if target==3 or data: return 0x100000000"),
    "binding_order": ("if target==2 and ordered: return as_u64(id)", "if target==2: return as_u64(id)"),
    "binding_field": ("and core_field_unsets_on_refusal(tag:, kind:)", "or core_field_unsets_on_refusal(tag:, kind:)"),
    "binding_site": ("if target==2: return 7", "if target==2: return 8"),
    "binding_reader": ("if status==26 or status==23: return 9", "if status==23: return 9"),
    "binding_theme": ("if themed: return 3", "if themed: return 1"),
    "binding_error": ("(mask&CP_LINKS_CONTROLS)==0 or not malformed_style", "(mask&CP_LINKS_CONTROLS)==0 and not malformed_style"),
})

EDITS.update({
    "declaration_image": ("begin+as_u64(i)<actions:", "begin+as_u64(i)<=actions:"),
    "declaration_id": ("rows.at(base+1+as_u32(msg[0]))", "rows.at(base+1)"),
    "declaration_offset": ("start=base+1+actions+as_u32(row)", "start=base+1+actions"),
    "declaration_slots": ("rows.at(start+i)==msg[3]", "rows.at(start+i)!=msg[3]"),
    "declaration_context": ("root: (flags&4)!=0, local: (flags&8)!=0", "root: (flags&4)!=0, local: (flags&4)!=0"),
    "declaration_page": ("msg[i+1]=rows.at(start+first+i)", "msg[i+1]=rows.at(start+i)"),
    "declaration_width": ("var n=count-first\n\tif n>=msg.len: n=msg.len-1", "var n=count-first\n\tif n>=msg.len: n=msg.len-2"),
    "declaration_short": ("at:, count: args.len): return 6", "at:, count: args.len): return 8"),
})

EDITS.update({
    "bank_heap_insert": ("s.agenda+=count", "s.agenda+=0"),
    "bank_heap_remove": ("s.agenda-=count", "s.agenda-=0"),
    "bank_shift": ("for i in at..<next: walk[i]=walk.at(i+count)", "for i in at..<next: walk[i]=walk.at(i)"),
    "bank_absent_cell": ("walk[base+2*i+1]=0", "walk[base+2*i+1]=1"),
    "bank_derive_base": ("let base=s.anchor_end+2*s.derived_count", "let base=2*s.derived_count"),
    "leaf_list": ("id==28 or id==54)) or", "id==28)) or"),
    "leaf_slice": ("if n<1 or n>3 or n!=ce_roster", "if n<1 or n>2 or n!=ce_roster"),
    "leaf_upper": ("or id==45 or id==56 or id==62", "or id==45 or id==62"),
    "leaf_split": ("id==38 or id==41 or id==45", "id==38 or id==45"),
    "leaf_parse": ("id==41 or id==45 or id==56", "id==41 or id==56"),
    "leaf_target": ("n:, list: first==14", "n:, list: first!=14"),
})

EDITS.update({
    "body_dense": ("return id==size", "return id!=size"),
    "body_sparse": ("size==0 or previous<id", "size==0 or previous<=id"),
    "body_last": ("end=as_u32(words.at(base+1))", "end=first"),
    "body_seek": ("mid))<id: lo=mid+1", "mid))<=id: lo=mid+1"),
    "body_page": ("msg[2+i]=words.at(pos+i)", "msg[2+i]=words.at(pos)"),
    "body_ordinal": ("as_u64(prior+first)", "as_u64(first)"),
    "body_finish": ("filled>=count or received!=promised", "filled>=count"),
    "body_offset": ("next=received+as_u64(args.len/2)", "next=as_u64(args.len/2)"),
    "body_order": ("args.len%2!=0 or msg[1]!=received", "args.len%2!=0 or msg[1]==received"),
    "body_publish": ("op!=180 or not cp_body_complete", "op!=180 and not cp_body_complete"),
})

EDITS.update({
    "provider_marked": ("if mode==7: return 7", "if mode==7: return 5"),
    "provider_wire": ("if custom!=0: return 5", "if custom==0: return 5"),
    "provider_run": ("if custom!=0: return 5", "if (custom&1)!=0: return 5"),
    "provider_lower": ("if custom!=0: return 5", "if (custom&2)!=0: return 5"),
    "provider_mask": ("if custom>3: return 0", "if custom>4: return 0"),
    "provider_mode": ("if mode!=6: return 0", "if mode==6: return 0"),
})

EDITS.update({
    "resize_router": ("if not router or not mounted: return 0", "if not mounted: return 0"),
    "resize_crease": ("dual:, separating: 1, x:", "dual:, separating: 0, x:"),
    "resize_width": ("(as_u64(w)<<32)|as_u64(x)", "as_u64(x)"),
    "resize_whole": ("words[1]=words[3]", "words[1]=0"),
    "resize_position": ("if step-2<roots:", "if step-2<=roots:"),
    "resize_environment": ("if whole and env: return 3", "if env: return 3"),
    "resize_points": ("if step==0: return 1\n\t\tstep-=1", "if step==0: return 2\n\t\tstep-=1"),
    "resize_plain": ("else if staged: path=3", "else if staged: path=1"),
    "resize_settle": ("if sampled: path=2", "if sampled: path=1"),
    "resize_restore": ("if staged: path=path|4", "if staged: path=path|0"),
    "resize_save": ("if path==7: path=path|8", "if path==7: path=path|0"),
    "resize_sample": ("if sampled: path=path|16", "if sampled: path=path|0"),
})

EDITS.update({
    "host_surface": ("if kind==0 and data and book: return 1", "if kind==0 and book: return 1"),
    "host_clock": ("if not yes: return 5\n\t\t\tif live:", "if not yes: return 15\n\t\t\tif live:"),
    "host_stage": ("if live: return 4\n\t\t\treturn 9", "if live: return 9\n\t\t\treturn 9"),
    "host_read": ("kind==4 and data and book", "kind==4 and book"),
    "host_window": ("if kind==2 and book: return 6", "if kind==2 and data and book: return 6"),
    "host_refresh": ("if kind==3 and data: return 7", "if kind==3: return 7"),
    "host_restore_surface": ("if yes: return 16\n\t\t\treturn 11", "if yes: return 16\n\t\t\treturn 17"),
    "host_restore_facts": ("if yes: return 16\n\t\t\treturn 12", "if yes: return 16\n\t\t\treturn 17"),
    "host_restore_window": ("if kind==2: return 13", "if kind==2: return 17"),
    "host_restore_clock": ("if live: return 14", "if live: return 17"),
})

EDITS.update({
    "bound_map_before": ("msg[6]=cp_pane_bounds(state:, rows:, group:)", "msg[6]=0"),
    "bound_map_group": ("words[2*i]=item.key", "words[2*i]=as_u64(group)"),
    "bound_map_value": ("words[2*i+1]=item.modal", "words[2*i+1]=next"),
    "bound_map_input": ("key<=last or key>0xffffffff", "key<last or key>0xffffffff"),
    "bound_map_reserve": ("msg[6]>=as_u64(words.len/2)", "msg[6]>as_u64(words.len/2)"),
    "bound_map_ack": ("if applied: return 0\n\tmsg[0]=0", "if not applied: return 0\n\tmsg[0]=0"),
    "bound_map_clear": ("msg[5]=0\n\tif applied:", "msg[5]=1\n\tif applied:"),
})

EDITS.update({
    "time_turn_skip": ("if not cp_session_time_stage(live:, tick:,", "if cp_session_time_stage(live:, tick:,"),
    "time_turn_request": ("if tick: msg[0]=2", "if tick: msg[0]=1"),
    "time_turn_now": ("msg[1]=now\n\treturn 0", "msg[1]=0\n\treturn 0"),
    "time_turn_report": ("msg[0]==1 and changed", "msg[0]==2 and changed"),
    "time_turn_clear": ("msg[1]=0\n\tif not accepted: return 7", "msg[1]=1\n\tif not accepted: return 7"),
    "time_turn_refuse": ("if not accepted: return 7\n\tif report:", "if accepted: return 7\n\tif report:"),
    "time_turn_busy": ("msg.len!=2 or msg[0]!=0: return 8\n\tif not cp_session_time_stage", "msg.len!=2: return 8\n\tif not cp_session_time_stage"),
    "time_turn_unknown": ("msg[0]<1 or msg[0]>2: return 8", "msg[0]<1 or msg[0]>3: return 8"),
})

EDITS.update({
    "route_gate_absent": ("if not proposed: return 5", "if not proposed: return 7"),
    "route_gate_links": ("if not routes or not linked: return 7", "if not routes and not linked: return 7"),
    "route_gate_deny": ("if not yes: return 7\n\t\tif not reset:", "if not yes: return 5\n\t\tif not reset:"),
    "route_gate_reset": ("if not reset: return 5\n\t\treturn 2", "if reset: return 5\n\t\treturn 2"),
    "route_gate_decode": ("if not yes: return 5\n\t\treturn request+1", "if not yes: return 7\n\t\treturn request+1"),
    "route_gate_new": ("if request==2 or request==3:\n\t\tif not yes: return 5", "if request==2:\n\t\tif not yes: return 5"),
    "route_gate_overlap": ("if yes: return 6\n\t\treturn 5", "if yes: return 5\n\t\treturn 6"),
    "route_gate_stale": ("if not reset: return 0\n\tif request==2", "if not reset: return 5\n\tif request==2"),
    "route_gate_early": ("if yes: return 0\n\t\tif not proposed:", "if yes: return 1\n\t\tif not proposed:"),
})

EDITS.update({
    "mutation_step_book": ("if data and book:\n\t\t\tmsg[0]=1", "if data or book:\n\t\t\tmsg[0]=1"),
    "mutation_step_error": ("if reply==3:\n\t\t\tmsg[0]=6", "if reply==3:\n\t\t\tmsg[0]=5"),
    "mutation_step_full": ("if submitted==0xffffffff: return 6", "if submitted==0xfffffffe: return 6"),
    "mutation_step_value": ("if reply==2:\n\t\t\tif submitted==", "if reply==1:\n\t\t\tif submitted=="),
    "mutation_step_refresh": ("if reply==1:\n\t\t\tmsg[0]=3", "if reply==1:\n\t\t\tmsg[0]=5"),
    "mutation_step_extra": ("if msg[1]!=submitted+1: return 8", "if msg[1]!=submitted: return 8"),
    "mutation_step_index": ("msg[2]+=1\n\telse: return 8\n\tmsg[0]=4", "msg[2]+=2\n\telse: return 8\n\tmsg[0]=4"),
    "mutation_step_first": ("msg[3]=as_u64(reply)\n\t\t\treturn 0", "msg[3]=1\n\t\t\treturn 0"),
    "mutation_step_finish": ("if msg[2]==msg[1]: msg[0]=5", "if msg[2]!=msg[1]: msg[0]=5"),
    "mutation_step_map": ("for i in prior..<keys.len: tags[i]=4", "for i in prior..<keys.len: tags[i]=3"),
    "mutation_step_order": ("i>0 and keys[i-1]>=keys[i]", "i>0 and keys[i-1]>keys[i]"),
})

EDITS.update({
    "math_call_max": ("return id==6 or id==7 or id==52", "return id==7 or id==52"),
    "math_call_min": ("return id==6 or id==7 or id==52", "return id==6 or id==52"),
    "math_call_sin": ("id==7 or id==52 or id==53 or id==57", "id==7 or id==53 or id==57"),
    "math_call_cos": ("id==7 or id==52 or id==53 or id==57", "id==7 or id==52 or id==57"),
    "math_call_range": ("id==7 or id==52 or id==53 or id==57", "id==7 or id==52 or id==53"),
    "math_call_offset": ("ce_math(edit f: frame, id:, s: args, b:,", "ce_math(edit f: frame, id:, s: args, b: 5,"),
})

EDITS.update({
    "format_call_borrow": ("if id==4 and first==2: return 0", "if id==4 and first==2: return CE_BAD"),
    "format_call_bool": ("bit: h[p+1]!=0): return writer.err", "bit: h[p+1]==0): return writer.err"),
    "format_call_number": ("var mode: u32=0\n\t\tvar places:", "var mode: u32=1\n\t\tvar places:"),
    "format_call_places": ("mode=id-47", "mode=id-48"),
    "format_call_fixed": ("if id==4 or id==49 or id==50:", "if id==4 or id==50:"),
    "format_call_decimal": ("if id==4 or id==49 or id==50:", "if id==4 or id==49:"),
    "format_call_detail": ("frame.detail=1\n\tvar empty:", "frame.detail=0\n\tvar empty:"),
})

EDITS.update({
    "pack_values_cap": ("let needed=msg[0]+width+count", "let needed=msg[0]+width"),
    "pack_values_depth": ("depth==31 and count!=0", "depth==30 and count!=0"),
    "pack_values_count": ("msg[3+depth]=count<<32", "msg[3+depth]=1<<32"),
    "pack_values_tag": ("edit w:, b: tag): return 6", "edit w:, b: 3): return 6"),
    "pack_values_number": ("edit w:, raw: bits): return 6", "edit w:, raw: 0): return 6"),
    "pack_values_bool": ("edit w:, b: as_u32(bits)): return 6", "edit w:, b: 1): return 6"),
    "pack_values_len": ("edit w:, u: as_u32(bits)): return 6", "edit w:, u: 0): return 6"),
    "pack_values_text": ("edit w:, s: text): return 6", 'edit w:, s: b""): return 6'),
    "pack_values_index": ("msg[2]=index\n\t\t\treturn 1", "msg[2]=0\n\t\t\treturn 1"),
})

EDITS.update({
    "receipts_epoch": ("freeze[1]=host[CORE_HP_RECOVERY]", "freeze[1]=0"),
    "receipts_pending": ("freeze[0]=host[CORE_HP_RECOVERING]", "freeze[0]=0"),
    "receipts_empty": ("if not made: return 0", "if made: return 0"),
    "receipts_reject": ("if made and not accepted: return 16+CORE_STALE_BASE", "if made and not accepted: return 0"),
    "receipts_revision": ("edit h: host, made:, revision:, epoch:", "edit h: host, made:, revision: 1, epoch:"),
    "receipts_present": ("revision:, present:, edit res: epoch", "revision:, present: not present, edit res: epoch"),
    "receipts_recovery": ("present: request==1, recovery:", "present: request==2, recovery:"),
    "receipts_refusal": ("if status!=0: return status\n\tcore_host_settled", "if status==0: return status\n\tcore_host_settled"),
})

EDITS.update({
    "candidate_stage_clock": ("f64_from_bits(now)!=f64_from_bits(settled)", "now!=settled"),
    "candidate_stage_slot": ("msg[1]=id+1\n\tmsg[2]=1", "msg[1]=id\n\tmsg[2]=1"),
    "candidate_stage_owner": ("if local: msg[2]=2", "if not local: msg[2]=2"),
    "candidate_stage_replay": ("id>0xffffffff or id<msg[1]", "id>0xffffffff or id+1<msg[1]"),
    "candidate_stage_failure": ("msg[2]=3\n\t\treturn 3", "msg[2]=0\n\t\treturn 3"),
    "candidate_stage_success": ("msg[2]=0\n\tmsg[0]+=1\n\treturn 0", "msg[2]=0\n\tmsg[0]+=2\n\treturn 0"),
})

EDITS.update({
    "precommit_selector": ("let stage=font and (selection&CP_LINKS_ROOT_FONT)!=0", "let stage=font"),
    "precommit_loan": ("let stage=font and (selection&CP_LINKS_ROOT_FONT)!=0", "let stage=(selection&CP_LINKS_ROOT_FONT)!=0"),
    "precommit_count": ("count>msg[2]: return 8\n\t\tif failed:", "count!=msg[2]: return 8\n\t\tif failed:"),
    "precommit_route": ("if routed and msg[1]<count:", "if msg[1]<count:"),
    "precommit_advance": ("msg[1]+=1\n\telse: return 8\n\tif routed", "msg[1]+=2\n\telse: return 8\n\tif routed"),
    "precommit_refusal": ("msg[0]=5\n\t\t\treturn 5\n\t\tmsg[1]+=1", "msg[0]=5\n\t\t\treturn 4\n\t\tmsg[1]+=1"),
})

EDITS.update({
    "guard_view_absent": ("if router==0x100000000:\n\t\t\tmsg[0]=5", "if router==0:\n\t\t\tmsg[0]=5"),
    "guard_view_parent": ("if reply==1 and (phase==1 or phase==3):", "if reply==1 and phase==3:"),
    "guard_view_hold": ("if reply==1 and (phase==1 or phase==3):", "if reply==1 and phase==1:"),
    "guard_view_slot": ("msg[1]=hold\n\t\t\treturn 1", "msg[1]=router\n\t\t\treturn 1"),
    "guard_view_true": ("else if reply==3: return 5", "else if reply==2: return 5"),
    "guard_view_source": ("msg[0]+=1\n\t\treturn 2\n\tmsg[0]=5", "msg[0]+=1\n\t\treturn 1\n\tmsg[0]=5"),
})

EDITS.update({
    "design_site_view": ("if declared!=0x100000000: site[3]=declared", "site[3]=declared"),
    "design_site_context": ("if repeated!=0: return site[0]|0x200000000", "if repeated==0: return site[0]|0x200000000"),
    "design_site_mount": ("site[2]=fixed\n\tif declared", "site[2]=0\n\tif declared"),
    "design_site_repeated": ("site[1]=repeated\n\tsite[2]=fixed", "site[1]=fixed\n\tsite[2]=fixed"),
})

EDITS.update({
    "design_turn_priority": ("if next==2: return 2\n\tif previous", "if next==1: return 2\n\tif previous"),
    "design_turn_old": ("if previous: return 1\n\treturn 0", "if previous: return 0\n\treturn 0"),
    "design_turn_order": ("if styles!=0: return 1\n\tif fields!=0: return 2", "if fields!=0: return 2\n\tif styles!=0: return 1"),
    "design_turn_abort": ("if failed: return 4\n\tif styles", "if failed: return 3\n\tif styles"),
    "design_turn_reject": ("if not accepted: return 0\n\tvar mask: u32=1", "if not accepted: return 1\n\tvar mask: u32=1"),
    "design_turn_removal": ("if next!=0: mask+=2", "if next==2: mask+=2"),
    "design_turn_theme": ("if mounted: mask+=4", "if not mounted: mask+=4"),
})

EDITS.update({
    "carry_slot_disabled": ("if enabled: request=1", "if not enabled: request=1"),
    "carry_slot_seed": ("if seeded:\n\t\t\trequest=2", "if not seeded:\n\t\t\trequest=2"),
    "carry_slot_init": ("if reply: request=3", "if not reply: request=3"),
    "carry_slot_name": ("query.len==name.len and query.eq_at(0,name)", "query.len==name.len"),
    "carry_slot_first": ("if index+1<rows: request=4", "if index+1<rows: request=9"),
    "carry_slot_type": ("else if phase==5: request=6", "else if phase==5: request=7"),
    "carry_slot_reset": ("else if not reply: request=8", "else if not reply: request=9"),
    "carry_slot_live": ("else: request=7\n\telse: return 10", "else: request=8\n\telse: return 10"),
})

EDITS.update({
    "boot_step_guard": ("if pos==cut and cursor[3]==0", "if pos!=cut and cursor[3]==0"),
    "boot_step_refusal": ("if reply==3:\n\t\t\tcursor[0]=10", "if reply==2:\n\t\t\tcursor[0]=10"),
    "boot_step_ask": ("if phase==3 and reply==2:\n\t\t\tif kept", "if phase==3 and reply==1:\n\t\t\tif kept"),
    "boot_step_kept": ("if kept: request=4", "if not kept: request=4"),
    "boot_step_fallback": ("else if carry and not guarded: request=6", "else if carry: request=6"),
    "boot_step_replace": ("if phase==4 and reply==2: request=5", "if phase==4 and reply==2: request=0"),
    "boot_step_carry": ("if phase==4 or phase==5:\n\t\t\tif carry", "if phase==4:\n\t\t\tif carry"),
    "boot_step_apply": ("if phase==6 and reply==2: request=7", "if phase==6 and reply==2: request=0"),
    "boot_step_dispatch": ("if data and index>=derives:", "if data and index>derives:"),
    "boot_step_id": ("cursor[2]=index-derives", "cursor[2]=index"),
})

EDITS.update({
    "refresh_batch_data": ("if not data: return 0\n\tstart=0", "if data: return 0\n\tstart=0"),
    "refresh_batch_runner": ("if plan_runner_owned_source(name): continue", "if not plan_runner_owned_source(name): continue"),
    "refresh_batch_all": ("var selected=sources==0", "var selected=sources!=0"),
    "refresh_batch_prefix": ("last-first==name.len and text.eq_at(first,name)", "text.eq_at(first,name)"),
    "refresh_batch_bytes": ("last-first==name.len and text.eq_at(first,name)", "last-first==name.len"),
    "refresh_batch_advance": ("first=last\n\t\tif selected:", "first=0\n\t\tif selected:"),
    "refresh_batch_compact": ("ends[sources+used]=as_u64(i-sources)", "ends[sources+used]=as_u64(used)"),
    "refresh_batch_end": ("if start!=text.len: return invalid", "if start>text.len: return invalid"),
})

EDITS.update({
    "pane_bank_position": ("if words.at(base+2*mid)<group", "if words.at(base+2*mid)<=group"),
    "pane_bank_lookup": ("if staging:\n\t\t\tfirst=end", "if not staging:\n\t\t\tfirst=end"),
    "pane_bank_snapshot": ("if s.pane_trial!=0xffffffff: return 8", "if s.pane_trial==0xffffffff: return 8"),
    "pane_bank_old": ("if exists: msg[6]=walk.at(base+at+1)", "if exists: msg[6]=0"),
    "pane_bank_insert": ("walk[dst+1]=msg[1]", "walk[dst+1]=msg[0]"),
    "pane_bank_remove": ("if msg[1]==0: size-=2", "if msg[1]==0: size-=0"),
    "pane_bank_live": ("if status==0: s.pane_live=trial", "if status==0: s.pane_live=0"),
    "pane_bank_active": ("else if raw+1==group: return true", "else if raw==group: return true"),
    "pane_bank_saturate": ("if group==0xffffffff: return true", "if group==0xffffffff: return false"),
    "pane_bank_prune": ("if not cp_bank_active(groups: args, group: key): continue", "if cp_bank_active(groups: args, group: key): continue"),
    "pane_bank_abort": ("at: end, count: trial)", "at: base, count: trial)"),
})

EDITS.update({
    "font_store_register": ("if s.font_kind!=3 or not cp_session_font_valid", "if s.font_kind==3 or not cp_session_font_valid"),
    "font_store_initial": ("s.font_host=as_u32(msg[0])", "s.font_host=0"),
    "font_store_fixed": ("if kind==1 and not cp_session_font_valid", "if kind==1 and cp_session_font_valid"),
    "font_store_ratio": ("s.font_value=value", "s.font_value=as_u64(as_u32(value))"),
    "font_store_kind": ("s.font_kind=as_u32(kind)", "s.font_kind=0"),
    "font_store_host": ("accepted: msg[0]!=0, present: true, host:", "accepted: msg[0]==0, present: true, host:"),
    "font_store_size": ("s.font_host=as_u32(words[2])", "s.font_host=as_u32(words[1])"),
    "font_store_resolve": ("payload: s.font_value, host: as_u32(msg[0])", "payload: s.font_value, host: s.font_host"),
})

EDITS.update({
    "font_cmd_forward": ("if forward: return 2\n\treturn 1", "if not forward: return 2\n\treturn 1"),
    "font_cmd_arity": ("commands[k+1]!=1", "commands[k+1]==1"),
    "font_cmd_kind": ("commands[k+2]==1,bits:", "commands[k+2]==0,bits:"),
    "font_cmd_medium": ('text.eq_at(0,b"medium")', 'text.eq_at(0,b"Medium")'),
    "font_cmd_share": ("payload=share.bits", "payload=0"),
    "font_cmd_keep": ("decisions[i]=2\n\t\t\tcontinue", "decisions[i]=1\n\t\t\tcontinue"),
    "font_cmd_pending": ("pending[2]=body", "pending[2]=payload"),
    "font_cmd_last": ("if action!=0: result=1", "if action==0: result=1"),
})

EDITS.update({
    "point_result_failure": ("if not failed:\n\t\tif core: return 8", "if failed:\n\t\tif core: return 8"),
    "point_result_core": ("if core: return 7\n\treturn 5", "if not core: return 7\n\treturn 5"),
    "point_result_invalid": ("if core: return 8\n\t\treturn 0", "if core: return 0\n\t\treturn 0"),
    "point_result_points": ("(as_u64(core_point_value(units: height))<<32)", "(as_u64(core_point_value(units: width))<<32)"),
})

EDITS.update({
    "split_store_seen": ("if pending:\n\t\t\tmsg[0]=s.split_trial", "if not pending:\n\t\t\tmsg[0]=s.split_trial"),
    "split_store_hinge": ("msg[1]=s.split_next", "msg[1]=s.split_hinge"),
    "split_store_finish": ("if msg[0]==1:\n\t\t\ts.split_live", "if msg[0]==0:\n\t\t\ts.split_live"),
    "split_store_install": ("s.split_hinge=s.split_next", "s.split_hinge=0"),
    "split_store_mount": ("s.split_live=msg[0]", "s.split_live=0"),
    "split_store_route": ("if msg[2]==0 or not s.mounted: return 0", "if msg[2]!=0 or not s.mounted: return 0"),
    "split_store_equal": ("s.split_live==head and s.split_hinge==hinge", "s.split_live==head or s.split_hinge==hinge"),
    "split_store_trial": ("s.split_trial=head", "s.split_trial=0"),
    "split_store_mask": ("(head>>34)!=0x20000000", "(head>>34)!=0x20000001"),
})

EDITS.update({
    "split_store_resize": ("words[0]=s.split_live", "words[0]=0"),
    "split_store_width": ("width=-1-as_i32(0xffffffff-raw)", "width=128"),
    "split_store_offered": ("words[2]=head", "words[2]=0"),
    "split_store_crease": ("s.split_next=words[1]", "s.split_next=0"),
    "split_store_whole": ("mounted: s.mounted, whole: msg[3]!=0", "mounted: s.mounted, whole: msg[3]==0"),
})

EDITS.update({
    "layout_step_poll": ("if not headers:\n\t\tcursor[0]=1", "if headers:\n\t\tcursor[0]=1"),
    "layout_step_eof": ("if reply==2:\n\t\t\tcursor[0]=5", "if reply!=2:\n\t\t\tcursor[0]=5"),
    "layout_step_item": ("cursor[0]=2\n\t\treturn 2\n\telse:", "cursor[0]=2\n\t\treturn 1\n\telse:"),
    "layout_step_fault": ("if reply==3:\n\t\t\tcursor[0]=5", "if reply!=3:\n\t\t\tcursor[0]=5"),
    "layout_step_advance": ("if phase!=0: at=index+1", "if phase!=0: at=index+2"),
    "layout_step_leaving": ("if at<leaving:", "if at<=leaving:"),
    "layout_step_entering": ("if at<entering:", "if at<=entering:"),
    "layout_step_index": ("at=0\n\tif at<entering:", "at=1\n\tif at<entering:"),
    "layout_step_end": ("if phase>4 or (reply!=1 and reply!=3)", "if phase>5 or (reply!=1 and reply!=3)"),
})

EDITS.update({
    "event_step_handler": ("if mode>=3: cursor[0]=2", "if mode>3: cursor[0]=2"),
    "event_step_argument": ("if mode==4 and reply==2: return 6", "if mode==3 and reply==2: return 6"),
    "event_step_other": ("if mode==4 and reply==2: return 6", "if mode==4 and reply==3: return 6"),
    "event_step_status": ("if reply!=1:\n\t\tcursor[0]=4", "if reply==1:\n\t\tcursor[0]=4"),
    "event_step_finish": ("if phase==3:\n\t\tcursor[0]=4\n\t\treturn 4", "if phase==3:\n\t\tcursor[0]=4\n\t\treturn 5"),
    "event_step_bound": ("words[2]=bound\n\t\twords[3]=declared", "words[2]=0\n\t\twords[3]=declared"),
    "event_step_declared": ("words[2]=bound\n\t\twords[3]=declared", "words[2]=bound\n\t\twords[3]=0"),
    "event_step_take": ("cursor[1]=words[0]\n\tcursor[0]=3", "cursor[1]=offered\n\tcursor[0]=3"),
    "event_step_drop": ("if mode>=3 and offered!=0: return 8", "if mode>=3 and offered==0: return 8"),
})

EDITS.update({
    "region_position_parent": ("s.region_parent=msg[3]", "s.region_parent=msg[4]"),
    "region_position_cut": ("s.region_cut=msg[4]", "s.region_cut=as_u64(as_u32(msg[4]))"),
    "region_position_present": ("let present=region.position!=0", "let present=region.position==0"),
    "region_position_static": ("if phase==1: msg[0]=1", "if phase==1: msg[0]=0"),
    "region_position_lookup": ("present and (phase==0 or phase==2)", "present and (phase==1 or phase==2)"),
    "region_position_visit": ("if phase==2: msg[0]=2", "if phase==2: msg[0]=1"),
    "region_position_loan": ("msg[1]=s.region_parent", "msg[1]=s.region_cut"),
    "region_position_ordinal": ("msg[2]=s.region_cut", "msg[2]=0"),
})

EDITS.update({
    "pane_props_ignored": ("if old[i]==0 and next[i]==0: continue", "if old[i]==0 or next[i]==0: continue"),
    "pane_props_author": ("old[i]==0 or live[i]!=old[i]", "old[i]==0 and live[i]!=old[i]"),
    "pane_props_saved": ("saved[i]=live[i]", "saved[i]=old[i]"),
    "pane_props_clear": ("if next[i]==0: values[i]=saved[i]", "if next[i]!=0: values[i]=saved[i]"),
    "pane_props_changed": ("if live[i]!=values[i]: changed=", "if live[i]==values[i]: changed="),
    "pane_props_fit": ("i-start==11 and detents.eq_at", "i-start==10 and detents.eq_at"),
    "pane_props_suffix": ("detents.len-start==11", "detents.len-start==10"),
    "pane_props_saturate": ("if width>33554431: return 2147483647", "if width>=33554431: return 2147483647"),
})

EDITS.update({
    "snapshot_step_gate": ("(data or kind==2) and (book or kind!=0)", "data and (book or kind!=0)"),
    "snapshot_step_book": ("book or kind!=0", "book or kind==2"),
    "snapshot_step_page": ("phase==3 and book: next=10", "phase==3: next=10"),
    "snapshot_step_lookup": ("if phase==1: next=4", "if phase==1: next=5"),
    "snapshot_step_current": ("if reply==3: cursor[1]=cursor[1]|4", "if reply!=3: cursor[1]=cursor[1]|4"),
    "snapshot_step_message": ("if reply!=1: cursor[1]=cursor[1]|2", "if reply==1: cursor[1]=cursor[1]|2"),
    "snapshot_step_value": ("if reply!=1: next=7", "if reply==1: next=7"),
    "snapshot_step_failure": ("if reply==1: next=14", "if reply!=1: next=14"),
    "snapshot_step_address": ("index:, failed: next==9", "index:, failed: next==8"),
    "snapshot_step_length": ("if cursor[3]<as_u64(CD_PAGE_CELLS):", "if cursor[3]<as_u64(CD_PAGE_CELLS-1):"),
})

EDITS.update({
    "failure_step_book": ("data and mounted and book and cursor[1]<count", "data and mounted and cursor[1]<count"),
    "failure_step_mount": ("mounted and book and cursor[1]<count", "book and cursor[1]<count"),
    "failure_step_list": ("if mode==2: cursor[1]=0", "if mode==2: cursor[1]=1"),
    "failure_step_tail": ("if reply==3 and mode!=1:", "if reply==3 and mode==1:"),
    "failure_step_head": ("cursor[2]=1\n\t\t\tnext=2", "cursor[2]=2\n\t\t\tnext=2"),
    "failure_step_slot": ("cell=cp_data_failure_cell(start:,", "cell=cp_data_failure_cell(start: start+1,"),
    "failure_step_order": ("if reply==1: next=4", "if reply==1: next=6"),
    "failure_step_fallback": ("if reply==1: next=6", "if reply==2: next=6"),
    "failure_step_continue": ("if cursor[1]<count: next=1", "if cursor[1]+1<count: next=1"),
})

EDITS.update({
    "book_step_data": ("if data and (mode==1 or (mounted and book)):", "if mode==1 or (mounted and book):"),
    "book_step_raw": ("mode==1 or (mounted and book)", "mounted and book"),
    "book_step_enable": ("if mode==4: next=8", "if mode==4: next=7"),
    "book_step_seal": ("if mode==3: next=7", "if mode==3: next=8"),
    "book_step_arguments": ("if mode==0: next=4", "if mode==0: next=5"),
    "book_step_failed": ("if reply!=3: next=3", "if reply==3: next=3"),
    "book_step_pending": ("cursor[1]=as_u64(reply==3)", "cursor[1]=as_u64(reply!=3)"),
    "book_step_settled": ("if mode==2: next=6", "if mode==2: next=9"),
})

EDITS.update({
    "read_step_priority": ("if resource: next=1", "if resource and not mutation: next=1"),
    "read_step_range": ("mutation and data and index<mutations", "mutation and data and index<=mutations"),
    "read_step_cell": ("index: as_u32(index), failed: true)", "index: as_u32(index), failed: false)"),
    "read_step_present": ("if reply==2 and slots!=0: next=3", "if reply!=2 and slots!=0: next=3"),
    "read_step_evaluate": ("if visit[6]!=0: next=5", "if visit[6]==0: next=5"),
    "read_step_continue": ("if cursor[1]<slots: next=3", "if cursor[1]+1<slots: next=3"),
    "read_step_result": ("if reply==2: next=6\n\t\t\telse if reply==3: next=7", "if reply==2: next=7\n\t\t\telse if reply==3: next=6"),
    "read_step_next": ("else if visit[0]!=0: next=4\n\t\tif next==0:", "else if visit[0]!=0: next=0\n\t\tif next==0:"),
})

EDITS.update({
    "observer_step_budget": ("cursor[2]=65536", "cursor[2]=65535"),
    "observer_step_comp": ("if pick==0: next=3", "if pick==0: next=1"),
    "observer_step_hit": ("if reply==2 and hit: next=13", "if reply==2 and not hit: next=13"),
    "observer_step_bound": ("if reply==3: next=14", "if reply==3: next=12"),
    "observer_step_chain": ("if mode==1: cursor[3]=(pick>>32)-1", "if mode==1: cursor[3]=(pick>>32)"),
    "observer_step_restore": ("cursor[3]=cursor[4]\n\t\t\tnext=7", "cursor[3]=0\n\t\t\tnext=7"),
    "observer_step_select": ("mode==2 and reply==2 and not unsettled", "mode==2 and reply==2 and unsettled"),
    "observer_step_fallback": ("if reply==1 and phase==4: next=7", "if reply==2 and phase==4: next=7"),
    "observer_step_derive": ("present: mode==1 or present", "present: mode==1 or not present"),
})

EDITS.update({
    "encode_step_mounted": ("if not mounted: next=14", "if mounted: next=14"),
    "encode_step_book": ("let cells=data and book", "let cells=data or book"),
    "encode_step_resources": ("if cursor[1]>=resources:", "if cursor[1]>resources:"),
    "encode_step_zero": ("if mutations==0: next=11", "if mutations==1: next=11"),
    "encode_step_page": ("if omit or reply==2: next=6", "if omit and reply==2: next=6"),
    "encode_step_mutation": ("if cursor[1]<mutations: next=9", "if cursor[1]<=mutations: next=9"),
    "encode_step_copy": ("if not cells: next=13", "if cells: next=13"),
    "encode_step_pair": ("failed: next==10)", "failed: next==9)"),
    "encode_step_span": ("if omit or facts[i-1]==1: continue", "if omit and facts[i-1]==1: continue"),
})

EDITS.update({
    "hook_step_ready": ("if not s.ready or msg.len<3 or msg[0]>2:", "if msg.len<3 or msg[0]>2:"),
    "hook_step_length": ("msg.len<3 or msg[0]>2:", "msg.len<=3 or msg[0]>2:"),
    "hook_step_mode": ("if s.mounted and request!=0:", "if s.mounted and request==0:"),
    "hook_step_retire": ("msg[1]=as_u64(s.action_hook)", "msg[1]=0"),
    "hook_step_install": ("s.action_hook=request==1", "s.action_hook=request==2"),
    "hook_step_replace": ("msg[2]=as_u64(s.action_hook)", "msg[2]=0"),
    "hook_step_read": ("msg[0]=as_u64(s.action_hook)", "msg[0]=0"),
})

EDITS.update({
    "design_scan_empty": ("if fact!=0: next=2", "if fact==0: next=2"),
    "design_scan_style": ("if fact!=0: next=3", "if fact==0: next=3"),
    "design_scan_terminal": ("else if phase==3 and terminal: next=4", "else if phase==3 and not terminal: next=4"),
    "design_scan_literal": ("literal: (fact&1)!=0", "literal: (fact&1)==0"),
    "design_scan_display": ("display: (fact&2)!=0", "display: (fact&2)==0"),
    "design_scan_grid": ("grid: (fact&4)!=0", "grid: (fact&4)==0"),
    "design_scan_field": ("field: (fact&8)!=0", "field: (fact&8)==0"),
    "design_scan_refuse": ("phase==7 and fact!=0: next=8", "phase==7 and fact==0: next=8"),
    "design_scan_advance": ("if cursor[2]<cursor[3]: next=2", "if cursor[2]<=cursor[3]: next=2"),
})

EDITS.update({
    "direct_step_width": ("msg.len!=35 and msg.len!=68", "msg.len!=35 and msg.len!=67"),
    "direct_step_bound": ("msg[1]>as_u64(last-3)", "msg[1]>=as_u64(last-3)"),
    "direct_step_retry": ("msg[last]=needed", "msg[last]=needed+1"),
    "direct_step_clear": ("msg[last]=0\n\tif last==34", "msg[last]=1\n\tif last==34"),
    "direct_step_depth": ("depth==64 and count!=0", "depth==63 and count!=0"),
    "direct_step_loan": ("last==34 and depth==31", "last!=34 and depth==31"),
})

EDITS.update({
    "runtime_step_parent": ("if kind!=5: bits=as_u64(data.read_u32_le(header+1))", "if kind!=5: bits=0"),
    "runtime_step_bits": ("code==1: v=plan_value_number(bits)", "code==1: v=plan_value_number(0)"),
    "runtime_step_order": ("dst[as_u32(pos)+1]=bits", "dst[as_u32(pos)+1]=0"),
    "runtime_step_frame": ("and depth==last-3 and count!=0", "and depth==last-4 and count!=0"),
    "runtime_step_tail": ("if r.pos!=data.len: return 12", "if r.pos!=data.len: return 0"),
    "runtime_step_bool": ("if bits>1: return 12", "if bits>2: return 12"),
    "runtime_step_utf8": ("if not plan_utf8(data:, offset: r.pos, len: n): return 12", "if n==0: return 12"),
    "runtime_step_record": ("kind: code-1, borrow: false", "kind: 6, borrow: false"),
    "runtime_step_cleanup": ("let discarded=plan_values_discard(edit slots:, cells:, stack: values)", "let discarded=false"),
})

EDITS.update({
    "batch_step_state": ("msg[0]=0\n\tif not mounted: return 0\n\tif pairs.len", "msg[0]=0\n\tif mounted: return 0\n\tif pairs.len"),
    "batch_step_room": ("if count>=msg.len: return 6\n\tvar expected", "if count>msg.len: return 6\n\tvar expected"),
    "batch_step_bool": ("tag==2 and word>1", "tag==2 and word>3"),
    "batch_step_end": ("if expected!=as_u64(data.len): return 8", "if expected>as_u64(data.len): return 8"),
    "batch_step_offset": ("pos+=size\n\t\tvar update", "pos+=0\n\t\tvar update"),
    "batch_step_position": ("var update=call[0]", "var update: u64=0"),
    "batch_step_view": ("if append: update=update|0x100000000", "if not append: update=update|0x100000000"),
    "batch_step_identity": ("let id=pairs[i*2]&0xffffffff", "let id=pairs[i*2]&0xff"),
})

from queue_mutations import QUEUE_EDITS
EDITS.update(QUEUE_EDITS)

EDITS.update({
    'page_mount_owner': ('rows[index*5+2]!=PLAN_NONE', 'rows[index*5+2]==PLAN_NONE'),
    'page_mount_flat': ('flat[2*i]=view.resource', 'flat[2*i]=CP_ROWS_NONE'),
    'page_mount_end': ('if ends.at(j)==pc: nested=true', 'if ends.at(j)==pc: nested=false'),
    'page_mount_scope': ('if id>deriving or id>=flats.len/2', 'if id>=deriving or id>=flats.len/2'),
    'page_mount_index': ('cd_length_index(has_field: op==7', 'cd_length_index(has_field: op==8'),
})

EDITS.update({
    'loan_heap_space': ('var writer=ce_writer(as_u64(heap.len))', 'var writer=ce_writer(2310)'),
    'loan_heap_limit': ('if size>(0x7fffffff-2310)/2', 'if size>=(0x7fffffff-2310)/2'),
    'loan_heap_small': ('if size<=1149: return 0', 'if size<1149: return 0'),
    'loan_heap_copy': ('return 2310+2*as_u32(size)', 'return 2310+as_u32(size)'),
})
