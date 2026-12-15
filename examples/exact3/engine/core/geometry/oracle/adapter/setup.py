from pathlib import Path
src=Path("workspace/engine/core/src")
def section(s,start,end,body):
    assert s.count(start)==1,start
    i=s.index(start)
    return s[:i]+body+s[s.index(end,i):]

p=src/"layout_seam/kind.rs"
s=section(p.read_text(),"pub const fn native_button_size", "#[derive(Clone","""pub fn native_button_size()->[i32;2] {
    let v=core_k::core_native_button_size().unwrap();
    [v as i32,(v>>32) as i32]
}
pub fn form_control_size(kind:LayoutKind)->Option<[i32;2]>{
    let v=core_k::core_form_control_size(kind as u32).unwrap();
    (v!=u64::MAX).then_some([v as i32,(v>>32) as i32])
}

""")
s=s[:s.index("    pub fn is_form_control")]
for method,entry in [("form_control","form"),("top_layer","top"),("text","text"),("table_part","table"),("leaf","leaf")]:
    s+="    pub fn is_"+method+"(self)->bool {core_k::core_kind_"+entry+"(self as u32).unwrap()}\n"
s+="""    pub fn accepts_child(self,child:Self)->bool {
        core_k::core_kind_child(self as u32,child as u32).unwrap()
    }
    pub(crate) fn wire(n:u32)->Option<Self> {
        core_k::core_kind_wire(n).unwrap().then(||Self::ALL[n as usize])
    }
}
"""
p.write_text(s.replace("use crate::style_ir::named;",""))
