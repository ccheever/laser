QUEUE_EDITS = {
    "cmdpool_step_live": ("if live: list=cp_runtime_decode", "if not live: list=cp_runtime_decode"),
    "cmdpool_step_loan": ("if live and (text!=0 or length==0)", "if live and text!=0"),
    "cmdpool_step_arity": ("data.read_u32_le(pos+1)!=arity", "data.read_u32_le(pos+1)==arity"),
    "cmdpool_step_policy": ("first: s.command_loan, live:)", "first: s.command_loan, live: false)"),
    "cmdpool_step_body": ("fields[1]=list.payload", "fields[1]=0"),
    "cmdpool_step_row": ("msg[dst+2+i]=bits", "msg[dst+2+i]=bits>>8"),
    "cmdpool_step_release": ("if handle!=0:\n\t\t\tif not plan_value_release", "if handle==0:\n\t\t\tif not plan_value_release"),
}

QUEUE_EDITS.update({
    "codec_step_depth": ("if msg.len<69: return 8", "if msg.len<68: return 8"),
    "codec_step_tag": ("if plan_value_tag(root)==255: return false", "if plan_value_tag(root)!=255: return false"),
    "codec_step_release": ("return plan_value_release(edit slots:, cells:, v: root)", "return false"),
    "codec_step_bytes": ("edit w:, s: text): return 6", 'edit w:, s: b""): return 6'),
    "codec_step_f64": ("edit w:, raw: bits): return 6", "edit w:, raw: 0): return 6"),
    "codec_step_word": ("edit w:, u: as_u32(bits)): return 6", "edit w:, u: 1): return 6"),
})

QUEUE_EDITS.update({
    "header_step_start": ("flags>7 or start>count or router", "flags>7 or start>=count or router"),
    "header_step_limit": ("flags>7 or start>count or router", "flags>8 or start>count or router"),
    "header_step_skip": ("if router!=as_u64(i)+1", "if router!=as_u64(i)"),
    "header_step_omit": ("i!=0 or (flags&2)==0", "i!=0 or (flags&1)==0"),
    "header_step_end": ("start=as_u32(ends[i-1])", "start=as_u32(ends[i])"),
    "header_step_hash": ("bits: as_u64(stop-start), width: 8", "bits: as_u64(stop), width: 8"),
})

QUEUE_EDITS.update({
    "wide_step_count": ("slots<=0xffffffff-params", "slots<0xffffffff-params"),
    "wide_step_argument": ("writes>0xffffffff-params", "writes>=0xffffffff-params"),
    "wide_step_tags": ("if tags[i]!=0: msg[4]=1", "if tags[i]!=1: msg[4]=1"),
    "wide_step_bad": ("if tags[i]>2: return 8", "if tags[i]>3: return 8"),
    "wide_step_type": ("if msg[4]==0: return cp_session_intents", "if msg[4]!=0: return cp_session_intents"),
    "wide_step_shape": ("if as_u64(tags.len)!=as_u64(initial.len)+params", "if as_u64(tags.len)>as_u64(initial.len)+params"),
})

QUEUE_EDITS.update({
    "init_step_seed": ("if carry and seed: return 1", "if carry: return 1"),
    "init_step_placeholder": ("if kind<=2:\n\t\t\tif carry", "if kind<2:\n\t\t\tif carry"),
    "init_step_router": ("if kind==3: return 4\n\t\treturn 5", "if kind==3: return 5\n\t\treturn 5"),
    "init_step_setting": ("if reply==0: return 6\n\t\treturn 8", "if reply!=0: return 6\n\t\treturn 8"),
    "init_step_eval": ("if phase==6 or phase==7:\n\t\tif reply!=0: return 14", "if phase==6 or phase==7:\n\t\tif reply==0: return 14"),
    "init_step_journal": ("if phase==8:\n\t\tif reply!=0: return 19\n\t\treturn 9", "if phase==8:\n\t\tif reply!=0: return 19\n\t\treturn 11"),
    "init_step_type": ("if not second and reply==2: return 17", "if reply==2: return 17"),
    "init_step_phase": ("if second: return 12\n\t\tif carry: return 10", "if second: return 11\n\t\tif carry: return 10"),
    "init_step_carry": ("if carry: return 10\n\t\treturn 11", "if carry: return 11\n\t\treturn 11"),
    "init_step_source": ("if phase==3 or phase==11:\n\t\tif reply!=0: return 14", "if phase==3 or phase==11:\n\t\tif reply==2: return 14"),
})

QUEUE_EDITS.update({
    "program_step_count": ("cursor[2]+=as_u64(unsettled[i])", "cursor[2]+=1"),
    "program_step_filter": ("unsettled[as_u32(cursor[1])]!=0", "unsettled[as_u32(cursor[1])]==0"),
    "program_step_ordinal": ("if phase==2: cursor[1]+=1", "if phase==2: cursor[1]+=2"),
    "program_step_guard": ("if guards!=0: next=3", "if guards==0: next=3"),
    "program_step_admit": ("else if phase==4: next=5", "else if phase==4: next=6"),
    "program_step_action": ("if cursor[1]<actions: next=6", "if cursor[1]<=actions: next=6"),
    "program_step_timer": ("else if (selection&CP_LINKS_TIMERS)!=0: next=7", "else if (selection&CP_LINKS_TIMERS)==0: next=7"),
    "program_step_stop": ("else if failed: next=8", "else if failed: next=0"),
})

QUEUE_EDITS.update({
    "regboot_step_borrow": ("if not ready: return 16", "if ready: return 16"),
    "regboot_step_shape": ("flags+cp_links_selected_regions", "flags*cp_links_selected_regions"),
    "regboot_step_cells": ("flags=4\n\tif (selection&CP_LINKS_WINDOWS)", "flags=0\n\tif (selection&CP_LINKS_WINDOWS)"),
    "regboot_step_authored": ("if (selection&CP_LINKS_WINDOWS)!=0: flags+=8", "if (selection&CP_LINKS_WINDOWS)==0: flags+=8"),
    "regboot_step_lazy": ("if parent and contextual and not ready", "if parent or (contextual and not ready)"),
    "regboot_step_fallback": ("parent and not (contextual and eager)", "parent and (contextual and eager)"),
    "regboot_step_direct": ("if windowed and not authored: return 3", "if windowed and not authored: return 2"),
    "regboot_step_keyed": ("if not windowed: requests=2", "if not windowed: requests=0"),
    "regboot_step_regions": ("if (shape&8)!=0: requests+=4", "if (shape&8)==0: requests+=4"),
    "regboot_step_positions": ("if result!=0 and kept: result+=4", "if result!=0: result+=4"),
})

QUEUE_EDITS.update({
    "fieldboot_step_terminal": ("if phase==1 and terminal: return 2", "if phase==1 and not terminal: return 2"),
    "fieldboot_step_extra": ("if phase!=3: return 3", "if phase==3: return 3"),
    "fieldboot_step_context": ("if contextual: return 5", "if not contextual: return 5"),
    "fieldboot_step_words": ("(selection&CP_LINKS_PROPERTY_WORDS)!=0 and columns and input", "(selection&CP_LINKS_PROPERTY_WORDS)==0 and columns and input"),
    "fieldboot_step_column": ("(selection&CP_LINKS_PROPERTY_WORDS)!=0 and columns and input", "(selection&CP_LINKS_PROPERTY_WORDS)!=0 and input"),
    "fieldboot_step_input": ("(selection&CP_LINKS_PROPERTY_WORDS)!=0 and columns and input", "(selection&CP_LINKS_PROPERTY_WORDS)!=0 and columns"),
    "fieldboot_step_paint": ("if reply==2: return 6\n\t\treturn 7", "if reply==1: return 6\n\t\treturn 7"),
    "fieldboot_step_literal": ("if phase==6:\n\t\tif reply!=0: return 0", "if phase==6:\n\t\tif reply==0: return 0"),
    "fieldboot_step_lengths": ("if data and (selection&CP_LINKS_PAGINATED)!=0: return 8", "if (selection&CP_LINKS_PAGINATED)!=0: return 8"),
    "fieldboot_step_failure": ("if reply!=0: return 13\n\tif phase==7:", "if reply==0: return 13\n\tif phase==7:"),
    "fieldboot_step_journal": ("phase==8 or phase==10:\n\t\tif reply!=0: return 15", "phase==8 or phase==9:\n\t\tif reply!=0: return 15"),
})

QUEUE_EDITS.update({
    "publish_step_view": ("((ordinal+1)<<32)|1", "(ordinal<<32)|1"),
    "publish_step_forms": ("if forms: return ((ordinal+1)<<32)|1", "if not forms: return ((ordinal+1)<<32)|1"),
    "publish_step_theme": ("if theme and present: return 2", "if present: return 2"),
    "publish_step_value": ("if theme and present: return 2", "if theme: return 2"),
    "publish_step_style": ("if forms or cp_session_property_error(mask:", "if cp_session_property_error(mask:"),
    "publish_step_refuse": ("malformed_style: reply==1): return 7", "malformed_style: reply==2): return 7"),
    "publish_step_reads": ("if not reads: return 0\n\tif forms:", "if reads: return 0\n\tif forms:"),
    "publish_step_target": ("if forms: return 5\n\treturn 4", "if forms: return 4\n\treturn 5"),
})

QUEUE_EDITS.update({
    "attach_step_link": ("if owner[0]==0 or not linked: return 8", "if owner[0]==0: return 8"),
    "attach_step_pending": ("(selection&CP_LINKS_WINDOWS)!=0 and pending", "(selection&CP_LINKS_WINDOWS)!=0 and not pending"),
    "attach_step_kept": ("if not kept: return 8\n\t\t\treturn 3", "if kept: return 8\n\t\t\treturn 3"),
    "attach_step_parent": ("if node==parent:\n\t\towner[0]=1", "if node!=parent:\n\t\towner[0]=1"),
    "attach_step_site": ("owner[1]=site\n\tif ordinal+1!=cut:", "owner[1]=site&0xffffffff\n\tif ordinal+1!=cut:"),
    "attach_step_cut": ("if ordinal+1!=cut: return 0", "if ordinal!=cut: return 0"),
    "attach_step_order": ("if not linked or owner[0]==0: return 8", "if not linked: return 8"),
})

QUEUE_EDITS.update({
    "bootfinish_step_fatal": ("if phase<2 or phase>4: return 9\n\t\treturn 8", "if phase<2 or phase>4: return 9\n\t\treturn 0"),
    "bootfinish_step_columns": ("if phase==0 and columns: return 1", "if phase==0 and not columns: return 1"),
    "bootfinish_step_splits": ("if phase<2 and splits: return 2", "if phase<1 and splits: return 2"),
    "bootfinish_step_time": ("if phase<3 and live: return 3", "if phase<3 and not live: return 3"),
    "bootfinish_step_prepare": ("if phase<4 and data and book: return 4", "if phase<4 and book: return 4"),
    "bootfinish_step_clock": ("if phase<5 and live: return 5", "if phase<5 and not live: return 5"),
    "bootfinish_step_book": ("if phase<6 and data and book: return 6", "if phase<6 and data and not book: return 6"),
    "bootfinish_step_names": ("if phase<7 and data and (selection&CP_DATA_DELIVERED)!=0", "if phase<7 and (selection&CP_DATA_DELIVERED)!=0"),
})

QUEUE_EDITS.update({
    "router_step_declaration": ("if not declared: return 0\n\t\tif not linked: return 6", "if declared: return 0\n\t\tif not linked: return 6"),
    "router_step_link": ("if not linked: return 6\n\t\tif rooted:", "if linked: return 6\n\t\tif rooted:"),
    "router_step_rooted": ("if rooted: return 2\n\t\treturn 1", "if rooted: return 1\n\t\treturn 2"),
    "router_step_launch": ("if yes: return 3\n\t\treturn 7", "if not yes: return 3\n\t\treturn 7"),
    "router_step_admit": ("if yes: return 4\n\t\treturn 8", "if not yes: return 4\n\t\treturn 8"),
    "router_step_location": ("if last==3 and location!=CP_LINKS_NONE:", "if last==3 and location==CP_LINKS_NONE:"),
    "router_step_journal": ("if yes: return 5\n\t\treturn 0", "if not yes: return 5\n\t\treturn 0"),
})

QUEUE_EDITS.update({
    "sourcegate_step_needs": ("if data and cp_needs_data(resources:, fetches:): return 1", "if cp_needs_data(resources:, fetches:): return 1"),
    "sourcegate_step_send": ("if data and cp_uses_data(resources: 0, fetches: 0, key: text", "if not data and cp_uses_data(resources: 0, fetches: 0, key: text"),
    "sourcegate_step_reader": ("if data and text.len==22 and text.eq_at", "if text.len==22 and text.eq_at"),
    "sourcegate_step_time": ("if text.len==13 and text.eq_at(0,b\"prop.datetime\")", "if text.len>=13 and text.eq_at(0,b\"prop.datetime\")"),
    "sourcegate_step_root": ("(selection&CP_LINKS_ROOT_FONT)!=0 and cp_sets_root_font", "(selection&CP_LINKS_ROOT_FONT)==0 and cp_sets_root_font"),
    "sourcegate_step_local": ("else if data and cp_uses_data(resources: 0, fetches: 0, key:", "else if not data and cp_uses_data(resources: 0, fetches: 0, key:"),
})

QUEUE_EDITS.update({
    "seed_step_book": ("let book=data and (flags&1)!=0", "let book=(flags&1)!=0"),
    "seed_step_lower": ("if not linked: return 10\n\t\treturn 1", "if linked: return 10\n\t\treturn 1"),
    "seed_step_fault": ("if phase!=1: return 9\n\t\treturn 11", "if phase!=1: return 9\n\t\treturn 10"),
    "seed_step_live": ("if phase<2 and (flags&4)!=0:", "if phase<2 and (flags&4)==0:"),
    "seed_step_clock": ("if facts: return 3\n\t\treturn 2", "if facts: return 2\n\t\treturn 3"),
    "seed_step_kept": ("if phase<4 and data and entries!=0:", "if phase<4 and entries!=0:"),
    "seed_step_facts": ("if phase<5 and book and facts:", "if phase<5 and book:"),
    "seed_step_modals": ("if carry and seeded:\n\t\tif phase<6", "if carry:\n\t\tif phase<6"),
    "seed_step_surface": ("if phase<7 and book: return 7", "if phase<7 and data: return 7"),
    "seed_step_accounts": ("if phase<8 and book and accounts:", "if phase<8 and book:"),
})

QUEUE_EDITS.update({
    "modal_step_prop": ("if not prop or (id!=CP_LISTS_SEMANTIC_TAG and id!=44)", "if (id!=CP_LISTS_SEMANTIC_TAG and id!=44)"),
    "modal_step_id": ("id!=CP_LISTS_SEMANTIC_TAG and id!=44", "id!=CP_LISTS_SEMANTIC_TAG and id!=43"),
    "modal_step_literal": ("if not ready: return 4\n\tif id==CP_LISTS_SEMANTIC_TAG:", "if ready: return 4\n\tif id==CP_LISTS_SEMANTIC_TAG:"),
    "modal_step_dialog": ("text.len==6 and text.eq_at(0,b\"dialog\")", "text.len>=6 and text.eq_at(0,b\"dialog\")"),
    "modal_step_name": ("stop-start==text.len and names.eq_at(start,text)", "stop-start==text.len and not names.eq_at(start,text)"),
    "modal_step_key": ("if key!=CP_DATA_NONE: return (as_u64(key)<<32)|2", "if key!=CP_DATA_NONE: return 2"),
    "modal_step_duplicates": ("ids[i]=cp_session_modal_id(names:, ends:, text:)", "ids[i]=i"),
    "modal_step_dynamic": ("if picked==CP_DATA_NONE: dynamic=true", "if picked!=CP_DATA_NONE: dynamic=true"),
})

QUEUE_EDITS.update({
    "rootderive_step_skip": ("if unsettled: return 0\n\t\treturn 1", "if not unsettled: return 0\n\t\treturn 1"),
    "rootderive_step_direct": ("let alias=cp_direct(code:, load: 6)", "let alias=cp_direct(code:, load: 7)"),
    "rootderive_step_page": ("if paginated: return 2\n\t\telse:", "if not paginated: return 2\n\t\telse:"),
    "rootderive_step_cell": ("resource: as_u32(reply-1), projected: true", "resource: as_u32(reply), projected: true"),
    "rootderive_step_scope": ("cp_session_binding_scope(target: 2, ordered:, data:, id: index)", "cp_session_binding_scope(target: 2, ordered: false, data:, id: index)"),
    "rootderive_step_owned": ("if reply==0: return 17\n\t\treturn 5", "if reply!=0: return 17\n\t\treturn 5"),
    "rootderive_step_typed": ("if reply!=0: return 14+reply", "if reply!=0: return 14"),
    "rootderive_step_lengths": ("if phase==6 and (not data or not paginated)", "if phase==6 and not paginated"),
    "rootderive_step_install": ("if phase==5: return 13\n\tif phase==6", "if phase==5: return 12\n\tif phase==6"),
    "rootderive_step_abort": ("if reply!=0: return 14\n\tif phase==5:", "if reply!=0: return 13\n\tif phase==5:"),
})

QUEUE_EDITS.update({
    "setup_step_borders": ("borders and (selection&CP_LINKS_BORDERS)!=0: return 1", "borders and (selection&CP_LINKS_BORDERS)==0: return 1"),
    "setup_step_insets": ("if phase<2 and insets:", "if phase<2 and not insets:"),
    "setup_step_env": ("if environment: return 2\n\t\treturn 3", "if not environment: return 2\n\t\treturn 3"),
    "setup_step_math": ("if phase<4 and math: return 4", "if phase<4 and not math: return 4"),
    "setup_step_driver": ("if phase<5: return 5\n\tif phase<6 and (selection", "if phase<4: return 5\n\tif phase<6 and (selection"),
    "setup_step_baked": ("(selection&CP_LINKS_MOUNTED_STYLE)!=0: return 6", "(selection&CP_LINKS_MOUNTED_STYLE)==0: return 6"),
    "setup_step_name": ("if kinds[i]==0: return true", "if kinds[i]!=0: return true"),
})

QUEUE_EDITS.update({
    "resource_step_width": ("same_count: argc==width", "same_count: argc!=width"),
    "resource_step_source": ("query.eq_at(0,source)", "not query.eq_at(0,source)"),
    "resource_step_equal": ("ce_equal(a: left, b: right, bits: true)==1", "ce_equal(a: left, b: right, bits: false)==1"),
    "resource_step_types": ("compatible: phase!=3 or reply", "compatible: phase!=3 or not reply"),
    "resource_step_first": ("if matched==2: return 0", "if matched==1: return 0"),
    "resource_step_args": ("if cursor[2]<argc:", "if cursor[2]<=argc:"),
    "resource_step_empty": ("if not present or rows==0:", "if not present and rows==0:"),
    "resource_step_advance": ("cursor[1]+=1\n\tcursor[2]=0\n\tif cursor[1]==rows", "cursor[1]+=1\n\tcursor[2]=1\n\tif cursor[1]==rows"),
})
