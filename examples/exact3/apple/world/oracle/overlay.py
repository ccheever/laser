"""Replace implementation bodies only in the disposable adapter workspace."""
from pathlib import Path
import re

def region(s,a,b,new):
    start=s.index(a)
    stop=s.index(b,start+len(a))
    return s[:start]+new+s[stop:]

def body(s,name,new,prefix=''):
    start=s.index('fn '+name+'(',s.index(prefix))
    br=s.index('{',start)
    indentation=re.search(r'(?m)^( *)[^\n]*$',s[s.rfind('\n',0,start)+1:start])[1]
    stop=s.index('\n'+indentation+'}',br)
    return s[:br+1]+'\n'+new+s[stop:]

def change(s,a,b,count=1):
    assert s.count(a)==count,(a,s.count(a))
    return s.replace(a,b)

def session(s):
    s=body(s,'sanitize_safe_area','    safe.map(|v| k::aw_safe(v).unwrap())')
    s=body(s,'view_facts_with_safe','''    let v = k::aw_view(pixels[0], pixels[1], scale, safe[0], safe[1], safe[2], safe[3]).unwrap();
    ViewFacts { points:[v.x,v.y], scale:v.scale, safe:[v.top,v.right,v.bottom,v.left] }''')
    s=change(s,'surface_name.trim().is_empty()', '!k::aw_open(surface_name.as_bytes()).unwrap()')
    s=body(s,'wants_gamepad','''        k::aw_wants(self.ready(), self.status.wants_gamepad.load(Ordering::SeqCst), self.ended()).unwrap()''')
    s=change(s,'button <= 16','k::aw_button(button).unwrap()')
    s=change(s,'axis <= 5\n            && value.is_finite()','k::aw_axis(axis, value).unwrap()')
    s=change(s,'json.len() <= out_cap && json.len() <= MAX_RECORD_BYTES','k::aw_fits(json.len() as u64, out_cap as u64).unwrap()')
    s=change(s,'text.len() > MAX_RECORD_BYTES','!k::aw_fits(text.len() as u64, u64::MAX).unwrap()')
    s=change(s,'PAUSE_HIDDEN, !visible','PAUSE_HIDDEN, k::aw_pause(true,visible).unwrap()')
    s=change(s,'PAUSE_INTERRUPTED, suspended','PAUSE_INTERRUPTED, k::aw_pause(false,suspended).unwrap()')
    return s

def ffi(s):
    table=re.search(r'AW_NAMES: Slice\[u8\]=b"([^"]+)"',Path('ffi.lsrk').read_text())[1]
    s=body(s,'hid_usage_to_w3c_code','''    static NAMES: &str = "TABLE";
    let span = crate::k::aw_hid(usage).unwrap();
    (span.end != 0).then(|| &NAMES[span.start as usize..span.end as usize])'''.replace('TABLE',table))
    s=change(s,'match code {','match crate::k::aw_pressure(code).unwrap() {')
    s=body(s,'layer_facts','''    let v=crate::k::aw_view(width_px,height_px,scale,0.,0.,0.,0.).unwrap();
    let pix=crate::k::aw_layer(&v).unwrap();
    (pix.width!=0).then_some(([pix.width,pix.height],ViewFacts {points:[v.x,v.y],scale:v.scale,safe:[0.;4]}))''')
    s=change(s,'let text = std::str::from_utf8(bytes).ok()?;', '''if !crate::k::aw_valid(bytes).unwrap() {return None;}
    let text = std::str::from_utf8(bytes).expect("K validated UTF-8");''')
    s=s.replace('let phase = match phase {','let phase = match crate::k::aw_phase(phase).unwrap() {',1)
    for q in ('anchors','haptics'):
        s=change(s,q+'.len().min(out_cap)',f'crate::k::aw_drain({q}.len() as u64,out_cap as u64).unwrap() as usize')
    s=region(s,'    let mut len = why.0.len().min(out_cap);','    // SAFETY:', '''    let len = crate::k::aw_prefix(why.0.as_bytes(),out_cap as u64).unwrap() as usize;
''')
    s=region(s,'    if left.is_null()','    // SAFETY: Caller guarantees `left`','''    if !crate::k::aw_planar(left as u64, right as u64, frames).unwrap() {return 0;}
    let n = frames as usize;
''')
    return s

def apply(src):
    for file,patch in [('lib',session),('ffi',ffi)]:
        path=src/(file+'.rs')
        path.write_text(patch(path.read_text()))
