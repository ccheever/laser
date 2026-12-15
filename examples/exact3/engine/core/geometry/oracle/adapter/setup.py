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
here=Path(__file__).parent
p=src/"vm.rs"
s=section(p.read_text(),"        (self.steps as usize / 2)", "    }\n}", """        core_k::core_vm_mount_limit(self.steps).unwrap() as usize
""")
s=section(s,"    if rhs == 0 {","\n}\n\nuse alloc", """    let mut dst=[0u64;1];
    let status=core_k::core_vm_divide(lhs as u64,rhs as u64,&mut dst).unwrap();
    if status==0 {Ok(dst[0] as i64)} else {Err(k_fault(status))}""")
s+="""
fn k_fault(code:u32)->CoreFault {
    use CoreFault::*;
    match code {
        1=>DivByZero,4=>StepBudgetExceeded,5=>DepthBudgetExceeded,
        6=>InvalidOpcode,7=>UnsupportedOpcode,8=>TypeMismatch,
        9=>StackUnderflow,10=>OutOfBounds,11=>AllocationRefused,
        13=>InvalidPlan,14=>MalformedRecord,15=>MalformedStyle,
        16=>IntegerOverflow,_=>panic!("VM returned {code}")
    }
}
"""
p.write_text(s)
p=src/"vm/loader.rs"
p.write_text((here/"loader.rs").read_text())
p=src/"vm/dispatch.rs"
s=section(p.read_text(),"        let mut frame = VmFrame {","fn push_constant(",(here/"run.rs").read_text())
# Keep the handler symbols for the existing static table. No handler
# may execute outside the K dispatch loop.
s=s[:s.index("fn push_constant(")]
for name in ["push_constant","emit_text","divide","call","return_from_call"]:
    s+="fn "+name+"(_: &mut VmFrame<'_>,_:u32)->Result<(),CoreFault>{unreachable!()}\n"
p.write_text(s)
