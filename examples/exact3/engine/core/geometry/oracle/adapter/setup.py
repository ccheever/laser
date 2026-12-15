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
def method(s,cls,sig,body):
    i=s.index(sig,s.index("impl "+cls+" {"))
    start=s.index("{",i)+1
    end=s.index("\n    }",start)
    return s[:start]+"\n        "+body+s[end:]

p=src/"layout_seam/env.rs"
s=method(p.read_text(),"SegmentRect","pub fn is_valid(","core_k::core_env_rect(self.x.to_bits(),self.y.to_bits(),self.width.to_bits(),self.height.to_bits()).unwrap()")
s=method(s,"ViewportFold","pub fn validate(","k_validate(core_k::core_env_fold(&k_fold(self)).unwrap())")
s=method(s,"ViewportFold","pub fn active_segments(","&self.segments[..core_k::core_env_active(self.segment_count as u32).unwrap() as usize]")
s=method(s,"ViewportFold","pub fn segment(","self.segments.get(core_k::core_env_segment(self.cols as u32,self.rows as u32,self.segment_count as u32,x as u32,y as u32).unwrap() as usize).copied()")
s=method(s,"ViewportFold","pub fn vertical_split_bounds(","""let mut v=[0;3];
        core_k::core_env_split(&k_fold(self),viewport_width.to_bits(),&mut v).unwrap().then(||{
            let [a,b,c]=v.map(f32::from_bits);(a,b,c)
        })""")
s=method(s,"LayoutRegions","pub fn validate(","k_validate(core_k::core_env_regions(self.present,&k_regions(self)).unwrap())")
s=method(s,"LayoutRegions","pub fn edges_or(","""match core_k::core_env_band(self.present,region as u32).unwrap(){
            0=>safe_area, n=>self.edges[n as usize-1]
        }""")
s=method(s,"LayoutEnv","pub fn safe_area_units(","""let mut out=[0;4];
        for (i,point) in self.safe_area.iter().enumerate(){
            out[i]=i32::try_from(core_k::core_env_units(point.to_bits()).unwrap()).ok()?;
        }
        Some(out)""")
s=method(s,"LayoutEnv","pub fn validate(","""let mut words=[0;54];
        words[..4].copy_from_slice(&self.safe_area.map(f32::to_bits));
        words[4..6].copy_from_slice(&self.viewport.map(f32::to_bits));
        words[6..9].copy_from_slice(&[self.keyboard_gap.to_bits(),self.keyboard_height.to_bits(),self.regions.present as u32]);
        words[9..29].copy_from_slice(&k_regions(&self.regions));
        words[29..].copy_from_slice(&k_fold(&self.fold));
        k_validate(core_k::core_env_validate(&words).unwrap())""")
p.write_text(s+"\n"+(here/"environment.rs").read_text())
p=src/"layout_seam/driver.rs"
s=method(p.read_text(),"OwnerBlock","pub fn overlap_with(","""let gaps=[y,i64::from(self.size.width)-x-width,i64::from(self.size.height)-y-height,x];
        for (b,g) in band.iter_mut().zip(gaps){*b=core_k::core_owner_overlap(*b,g).unwrap();}
        band""")
s=method(s,"OwnerBlock","pub fn from_points(","""let mut v=[0;6];
        if !core_k::core_owner_from_points(width.to_bits(),height.to_bits(),&edges.map(f32::to_bits),&mut v).unwrap(){return None;}
        Some(Self{size:Constraints::new(v[0] as i32,v[1] as i32),band:core::array::from_fn(|i|v[i+2] as i32),
            cover,keyboard:None,reserved:0,minimum_margins:None,regions:None})""")
s=method(s,"ScrollBounds","pub fn travel(","""(core_k::core_scroll_travel(self.overflow_width,self.width).unwrap(),
            core_k::core_scroll_travel(self.overflow_height,self.height).unwrap())""")
p.write_text(s)
