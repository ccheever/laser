"""Each single change must compile and fail a replay test."""

FAULTS = [
    ('ring', 'count>=2', 'count>2'),
    ('ring', 'if count==cap:', 'if count!=cap:'),
    ('wake', 'op==7 and reply>0', 'op==7 and reply>=0'),
    ('wake', '0x100000006', '0x200000006'),
    ('wake', 'if reply<0: return 8', 'if reply<0: return 10'),
    ('wake', '|as_u64(mask)', '&as_u64(mask)'),
    ('wake', 'if op==14: return 15', 'if op==14: return 0'),
    ('labels', 'b"waiting_for_match"): return 3', 'b"waiting_for_match"): return 1'),
    ('labels', 'b"errors-only"): return 1', 'b"errors-only"): return 0'),
    ('labels', 'if sqlite: return 2', 'if sqlite: return 1'),
    ('labels', 'if (mask&4)!=0:', 'if (mask&4)==0:'),
    ('metrics', 'return (upper+u32_to_f64(as_u32(us)))/1000.0', 'return (upper+u32_to_f64(as_u32(us)))/100.0'),
    ('metrics', 'if cmp<0: lo=mid+1', 'if cmp>0: lo=mid+1'),
    ('metrics', 'ends[at]=start+key.len', 'ends[at]=start'),
    ('metrics', 'if step==2:', 'if step==3:'),
    ('hot', 'if s[0]==0 or s[2]==0:', 'if s[0]!=0 or s[2]==0:'),
    ('hot', 'if role==6:', 'if role==5:'),
    ('hot', 'ticket: s[4]+1', 'ticket: s[4]+2'),
    ('hot', 'if interval: return 2', 'if interval: return 1'),
    ('hot', 'if migrate_object: return 3', 'if migrate_object: return 2'),
    ('shape', 'name: b"state"', 'name: b"State"'),
    ('shape', 'if cursor==5 and (mask&8)==0:', 'if cursor==5 and (mask&8)!=0:'),
    ('status', 'if arg>=3: words', 'if arg>3: words'),
    ('status', 'words[i]=packet[i]', 'words[i]=packet[0]'),
    ('metrics', 'cell[0]=value\n\t\treturn 6', 'cell[0]=value\n\t\treturn 3'),
    ('native', 'b"tui.hot.dispose(cb) requires a function"', 'b"tui.hot.dispose(cb) requires an object"'),
    ('native', 'if available: return 0', 'if not available: return 0'),
    ('native', 'if active: return tui_native_text', 'if not active: return tui_native_text'),
    ('signature', 'name.len==key.len', 'name.len!=key.len'),
    ('signature', 'dst[0]=sig.ret_ty', 'dst[0]=sig.param_count'),
    ('signature', 'dst[j+1]=params[sig.first_param+j]', 'dst[j+1]=sig.ret_ty'),
    ('frames', 'stride=f+2', 'stride=f+3'),
    ('frames', 'if (mask&2)!=0:\n\t\t\tif base_validate(raster)', 'if (mask&2)==0:\n\t\t\tif base_validate(raster)'),
    ('frames', 'not (n>=0.0)', 'not (n>0.0)'),
    ('frames', 'frame[4]=as_u64(s)', 'frame[4]=as_u64(f)'),
]

FAULTS += [
    ("session","if state[1]==0: return 4","if state[1]!=0: return 4"),
    ("session","if x!=y: return 1","if x==y: return 1"),
    ("session","keys[keys.len-1]=event.generation","keys[keys.len-1]=0"),
    ("session","if keys[i]==target:", "if keys[i]!=target:"),
    ("session",'b"surface listener requires a function"','b"invalid surface listener"'),
]

FAULTS += [
    ("conversion", "if depth>64:", "if depth>=64:"),
    ("conversion", "if kind==4 and tag==4:", "if kind==4 and tag==3:"),
    ("conversion", "if kind==6 and tag==7:", "if kind==5 and tag==7:"),
    ("conversion", "==0x7ff0000000000000:", "!=0x7ff0000000000000:"),
    ("conversion", "if not plan_writer_f64(edit dst: buf,v: payload)", "if not plan_writer_f64(edit dst: buf,v: 0)"),
    ("conversion", "v: as_u32(payload)", "v: as_u32(payload)+1"),
]

FAULTS += [
    ("properties", 'b"onCapabilitiesChange"', 'b"onCapabilities"'),
    ("properties", 'b"presentPixels",slot: 5', 'b"presentPixels",slot: 6'),
    ("properties", 'b"mountGen"', 'b"generation"'),
    ("properties", 'b"dropped"', 'b"drop"'),
]

FAULTS += [
    ("args", "if arity!=count:", "if arity==count:"),
    ("args", "let list=plan_values_wire_tag(root)==6", "let list=plan_values_wire_tag(root)==7"),
    ("args", "if tag==2:", "if tag==3:"),
    ("args", "else if tag>=5:", "else if tag>5:"),
    ("args", "progress[1]=err.x", "progress[1]=err.y"),
]
