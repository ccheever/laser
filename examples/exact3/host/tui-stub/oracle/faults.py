"""Each single change must compile and fail a replay test."""

FAULTS = [('count>=2', 'count>2'),
 ('if count==cap:', 'if count!=cap:'),
 ('op==7 and reply>0', 'op==7 and reply>=0'),
 ('0x100000006', '0x200000006'),
 ('if reply<0: return 8', 'if reply<0: return 10'),
 ('|as_u64(mask)', '&as_u64(mask)'),
 ('if op==14: return 15', 'if op==14: return 0'),
 ('b"waiting_for_match"): return 3', 'b"waiting_for_match"): return 1'),
 ('b"errors-only"): return 1', 'b"errors-only"): return 0'),
 ('if sqlite: return 2', 'if sqlite: return 1'),
 ('if (mask&4)!=0:', 'if (mask&4)==0:'),
 ('return (upper+u32_to_f64(as_u32(us)))/1000.0',
  'return (upper+u32_to_f64(as_u32(us)))/100.0'),
 ('if cmp<0: lo=mid+1', 'if cmp>0: lo=mid+1'),
 ('ends[at]=start+key.len', 'ends[at]=start'),
 ('if step==2:', 'if step==3:'),
 ('if s[0]==0 or s[2]==0:', 'if s[0]!=0 or s[2]==0:'),
 ('if role==6:', 'if role==5:'),
 ('ticket: s[4]+1', 'ticket: s[4]+2'),
 ('if interval: return 2', 'if interval: return 1'),
 ('if migrate_object: return 3', 'if migrate_object: return 2'),
 ('name: b"state"', 'name: b"State"'),
 ('if cursor==5 and (mask&8)==0:', 'if cursor==5 and (mask&8)!=0:'),
 ('if arg>=3: words', 'if arg>3: words'),
 ('words[i]=packet[i]', 'words[i]=packet[0]'),
 ('cell[0]=value\n\t\treturn 6', 'cell[0]=value\n\t\treturn 3')]

FAULTS += [
    ('b"tui.hot.dispose(cb) requires a function"', 'b"tui.hot.dispose(cb) requires an object"'),
    ('if available: return 0', 'if not available: return 0'),
    ('if active: return tui_native_text', 'if not active: return tui_native_text'),
]

FAULTS += [
    ("name.len==key.len", "name.len!=key.len"),
    ("dst[0]=sig.ret_ty", "dst[0]=sig.param_count"),
    ("dst[j+1]=params[sig.first_param+j]", "dst[j+1]=sig.ret_ty"),
]
