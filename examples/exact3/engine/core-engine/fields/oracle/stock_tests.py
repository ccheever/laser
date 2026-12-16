"""K replays of the extra stock native library test, including wire bytes."""
kinds = {
    'carried': 'uses hints separator pointer refresh control dialog action'.split(),
    'projection': 'slot retained journal'.split(),
    'effects': 'shadow press edge transform motion keyframe'.split(),
    'publication': ['sitefacts'],
}


def test(kind, row):
    if kind == 'uses':
        word, pointer, reorder = row
        return f'''	if ce_uses_pointer(b"{word}")!={pointer} or ce_uses_reorder(b"{word}")!={reorder}: return false
'''
    if kind == 'shadow':
        n, wire = row
        if wire == '-': wire = ''
        return f'''	var packed: FixedArray[u32,72]=fixed_new()
	var layers: FixedArray[u32,63]=fixed_new()
	var dst: FixedArray[u8,280]=fixed_new()
	for j in 0..<{n}:
		packed[8*j+6]=255
		layers[7*j+5]=255
		layers[7*j+6]=255
	let raw=packed.as_slice().take({int(n)*8})
	if ce_fields_shadow_list(owned:false,borrowed:raw,local:packed.as_slice().take(0),edit dst:dst.as_mut_slice())!={len(wire)}: return false
	if not dst.as_slice().eq_at(0,b"{wire}"): return false
	dst[0]=0
	if ce_box_shadow_row(layers:layers.as_slice().take({int(n)*7}),edit dst:dst.as_mut_slice())!={len(wire)}: return false
	if not dst.as_slice().eq_at(0,b"{wire}"): return false
'''
    if kind == 'press':
        bits, flags, opacity, scale = row
        return f'''	var row: FixedArray[u32,6]=fixed_new()
	if ce_press_feedback_row(node:1,present:6,absolute:0,multiplier:{bits},factor:{bits},light:0,dark:0,edit row:row.as_mut_slice())!={5 if flags=='0' else 0}: return false
	if row[5]!={flags} or row[1]!={opacity} or row[2]!={scale}: return false
'''
    if kind == 'edge':
        code, effect, soft, hard = row
        return f'''	var r: FixedArray[u32,5]=fixed_new()
	if ce_scroll_edge_row(node:1,code:{code},hidden:0,edit row:r.as_mut_slice())!={0 if int(effect)|int(soft)|int(hard) else 5}: return false
	if r[1]!={effect} or r[2]!={soft} or r[3]!={hard}: return false
'''
    if kind == 'transform':
        tx, present, answer = row
        return f'''	var paint: FixedArray[u32,8]=fixed_new()
	var policy: FixedArray[u32,13]=fixed_new()
	var r: FixedArray[u32,20]=fixed_new()
	paint[0]={tx}
	if ce_transform_row(node:1,present:0,paint:paint.as_slice(),policy:policy.as_slice(),edit row:r.as_mut_slice())!={0 if present=='true' else 5}: return false
	if r[1]!={answer}: return false
'''
    if kind == 'keyframe':
        offset, x1, x2, level, flags, answer = row
        result = len(answer) if flags != '0' else -2-len(answer)
        code = f'''	var lists: FixedArray[u32,8]=fixed_new()
	var entries: FixedArray[u32,16]=fixed_new()
	var stops: FixedArray[u32,20]=fixed_new()
	var doc: FixedArray[u8,80]=fixed_new()
	var tmp: FixedArray[u8,512]=fixed_new()
	var dst: FixedArray[u8,256]=fixed_new()
	var r: FixedArray[u32,2]=fixed_new()
	lists[1]=1
	entries[1]=1
	entries[2]=0x42c80000
	entries[4]=0x3f800000
	entries[6]=1
	entries[7]=2
	entries[8]=3
	entries[15]=1
	stops[0]={offset}
'''
        if level == '1':
            code += f'\tstops[1]=6\n\tstops[2]={x1}\n\tstops[4]={x2}\n'
        elif level == '2':
            code += f'\tentries[9]=5\n\tentries[10]={x1}\n\tentries[12]={x2}\n'
        return code + f'''	let n=ce_fields_motion_document(owned:0,lists:lists.as_slice(),entries:entries.as_slice(),stops:stops.as_slice(),names:b"n",edit dst:doc.as_mut_slice())
	if n<0: return false
	if ce_keyframe_anim_row(node:7,entries:doc.as_slice().take(as_u32(n)),edit scratch:tmp.as_mut_slice(),edit dst:dst.as_mut_slice(),edit row:r.as_mut_slice())!={result}: return false
	if r[1]!={flags} or not dst.as_slice().eq_at(0,b"{answer}"): return false
'''
    if kind == 'motion':
        flags, wire = row
        return f'''	var lists: FixedArray[u32,8]=fixed_new()
	var entries: FixedArray[u32,16]=fixed_new()
	var stops: FixedArray[u32,20]=fixed_new()
	var doc: FixedArray[u8,58]=fixed_new()
	var tmp: FixedArray[u8,512]=fixed_new()
	var dst: FixedArray[u8,256]=fixed_new()
	var r: FixedArray[u32,2]=fixed_new()
	lists[1]=1
	entries[1]=2
	entries[2]=0x42c80000
	entries[4]=0x3f800000
	entries[6]=1
	entries[7]=2
	entries[8]=3
	entries[15]=1
	stops[0]=0x3f000000
	if ce_fields_motion_document(owned:0,lists:lists.as_slice(),entries:entries.as_slice(),stops:stops.as_slice(),names:b"go",edit dst:doc.as_mut_slice())!=58: return false
	if ce_keyframe_anim_row(node:1,entries:doc.as_slice(),edit scratch:tmp.as_mut_slice(),edit dst:dst.as_mut_slice(),edit row:r.as_mut_slice())!={len(wire)}: return false
	if r[0]!=1 or r[1]!={flags} or not dst.as_slice().eq_at(0,b"{wire}"): return false
'''
    if kind == 'slot':
        node, packed, decl, key, live = row
        return f'''	var hosts: FixedArray[u32,1]=fixed_new()
	var keys: FixedArray[u64,1]=fixed_new()
	var slot: FixedArray[u64,1]=fixed_new()
	var r: FixedArray[u32,2]=fixed_new()
	hosts[0]={node}
	keys[0]={packed}
	if ce_fields_properties(session:true,node:{node},hosts:hosts.as_slice(),held:keys.as_slice(),live:keys.as_slice(),resolved:hosts.as_slice(),fallback:true)!={0 if live=='true' else -1}: return false
	if ce_fields_slot(session:true,numbered:true,host_key:{packed},resolved:false,found:false,reader_key:0,edit dst:slot.as_mut_slice())!=0 or slot[0]!={packed}: return false
	if ce_place(has_site:true,declaration:{decl},first_key:1,utf8:false,edit result:r.as_mut_slice())!=0 or r[0]!={decl} or r[1]!={int(key=='true')}: return false
'''
    if kind == 'journal':
        count = int(row[0])
        return f'''	var ids: FixedArray[u32,{max(1,count)}]=fixed_new()
	var dst: FixedArray[u32,{max(1,count)}]=fixed_new()
	for i in 0..<{count}: ids[i]=i+1
	if ce_journal_lines(session:true,lines:ids.as_slice().take({count}),edit dst:dst.as_mut_slice())!={count}: return false
	for i in 0..<{count}:
		if dst[i]!=i+1: return false
'''
    if kind == 'retained':
        check=' or '.join(f'r[{i}]!={n}' for i,n in enumerate(row[0].split(',')))
        return f'''	var props: FixedArray[u32,13]=fixed_new()
	var order: FixedArray[u32,4]=fixed_new()
	var r: FixedArray[u32,4]=fixed_new()
	props[0]=1
	props[9]=2
	order[0]=9
	order[1]=4
	order[3]=9
	if ce_retained_strings(live:true,props:props.as_slice(),fields:order.as_slice(),edit dst:r.as_mut_slice())!=0: return false
	if {check}: return false
'''
    if kind == 'pointer':
        decl, present, cursor = row
        return f'''	var events: FixedArray[u32,1]=fixed_new()
	var cursors: FixedArray[u32,1]=fixed_new()
	var r: FixedArray[u32,4]=fixed_new()
	cursors[0]=2
	if ce_pointer_target(decl:{decl},events:events.as_slice().take(0),down:1,motion:2,up:3,cursors:cursors.as_slice(),edit result:r.as_mut_slice())!={0 if present=='true' else 5}: return false
	if r[3]!={2 if cursor=='true' else 0} or (r[0]|r[1]|r[2])!=0: return false
'''
    if kind == 'action':
        command, target, action = row
        return f'''	var spans: FixedArray[u32,2]=fixed_new()
	spans[1]=5
	if ce_fields_dialog_target(command:b"{command}",target:b"{target}",pool:b"sheet",ids:spans.as_slice())!={action}: return false
	if ce_run_dialog_command_button(command:b"{command}",target:{5 if target=='sheet' else 6},ids:spans.as_slice().tail(1))!={action}: return false
'''
    if kind == 'sitefacts':
        root, press, clip, sizing, header = row
        facts=sum(1<<i for i,v in enumerate((root,clip,sizing,press)) if v=='true')
        return f'''	var events: FixedArray[u32,1]=fixed_new()
	var values: FixedArray[u64,4]=fixed_new()
	if ce_fields_site_facts(parent:true,arm:false,horizontal:false,vertical:false,input:false,content:false,events:events.as_slice().take(0),press:1)!={facts}: return false
	if ce_fields_section_step(phase:0,region:false,tag:b"",is_list:false,has_parent:true,parent:0,has_arm:false,arm:0)!={3<<32 if header=='true' else 0}: return false
	if ce_fields_bind_step(parsed:0,literal:b"",edit values:values.as_mut_slice())!=0 or values[0]!=0: return false
'''
    result = row[0]
    if kind == 'hints': return f'\tif ce_keyboard_hints(explicit:true,retain:true,policy:b"")!={result}: return false\n'
    if kind == 'separator': return f'\tif ce_separator_role(appkit:true,is_box:true,tag:b"")!={result}: return false\n'
    if kind == 'dialog': return f'\tif ce_dialog_command_of(command:b"",target:b"")!={result}: return false\n'
    if kind == 'control': return f'\tif (ce_control_type_of(live:true,authored:0,fallback:0)!=0)!={result}: return false\n'
    if kind == 'refresh':
        return f'''	var events: FixedArray[u32,1]=fixed_new()
	if (ce_publish_refresh(enabled:false,scroll:false,decl:1,events:events.as_slice().take(0),refresh:1,present:false,active:false)>=0)!={result}: return false
'''
    raise ValueError(kind)
