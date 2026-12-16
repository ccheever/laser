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
p=src/"layout_seam/points.rs"
s=section(p.read_text(),"    let field = matches!","    FontSize {","""    let flags=core_k::core_point_font(kind as u32,style.white_space() as u32,
        style.text_overflow() as u32,style.text.weight as u32,start.weight as u32).unwrap();
""")
s=section(s,"        flags: u8::from(field)", "        leading_bits:", """        flags:flags as u8,
        weight:(flags>>16) as u16,
""")
s=section(s,"        if p[2] > p[1]", "impl PointFrame {", """        let mut units=[0;3];
        let [w,h,b]=p.map(f32::to_bits);
        if core_k::core_point_receipt(w,h,b,&mut units).unwrap()!=0{return Err(CoreFault::OutOfBounds)}
        Ok((Measurement{width:units[0] as i32,height:units[1] as i32,baseline:units[2] as i32},Some(p)))
    }
}
pub(super) fn points(n:i32)->f32{
    f32::from_bits(core_k::core_point_value(n).unwrap())
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointFrame([u32; 4], core::num::NonZeroU32);
""")
s=method(s,"Collapsed","pub fn push(","""let mut v=[self.chars as u64,self.words as u64,self.in_word as u64];
        assert_eq!(core_k::core_collapse(part.as_bytes(),&mut v).unwrap(),0);
        self.chars=v[0] as usize;
        self.words=v[1] as usize;
        self.in_word=v[2]!=0;""")
s=method(s,"Collapsed","pub fn length(","core_k::core_collapsed_length(self.chars as u64,self.words as u64).unwrap() as usize")
s=s[:s.index("pub(super) struct GridLines {")]+"""
pub(super) struct GridLines {
    font:i32, width:i32, grid:[u64;4], clamp:u32, pub(super) nowrap:bool,
}
impl GridLines {
    pub(super) fn new(font:MeasureFont<'_>,width:i32)->Self{
        let t=font.typography.copied().unwrap_or_default();
        let mut grid=[0;4];
        assert!(core_k::core_grid_start(font.size.units,width,t.spacing,t.whitespace as u32,&mut grid).unwrap());
        Self{font:font.size.units,width,grid,clamp:t.clamp,nowrap:t.whitespace==WHITE_SPACE_NOWRAP}
    }
    pub(super) fn line(&mut self,length:usize,count:usize)->Result<(),CoreFault>{
        if core_k::core_grid_line(length as u64,count as u64,&mut self.grid).unwrap()!=0 {return Err(CoreFault::IntegerOverflow)}
        Ok(())
    }
    pub(super) fn finish(self)->Result<Measurement,CoreFault>{
        let mut v=[0;3];
        if core_k::core_grid_finish(self.font,self.width,self.clamp,&self.grid,&mut v).unwrap()!=0 {return Err(CoreFault::IntegerOverflow)}
        Ok(Measurement{width:v[0],height:v[1],baseline:v[2]})
    }
}
"""
p.write_text(s)
p=src/"layout_seam/eligibility.rs"
s=section(p.read_text(),"/// Report the button", "#[cfg(test)]",(here/"gaps.rs").read_text())
p.write_text(s)
p=src/"vm/layout.rs"
s=section(p.read_text(),"const fn field(", "pub struct LayoutDescriptor", "")
s=s[:s.index("/// Bake a validated")]+(here/"compile.rs").read_text()
p.write_text(s.replace("    codec::{BinaryCodec, FieldDesc, FieldValue, TypeDesc, WireKind},\n",""))
p=src/"style_ir/range.rs"
s=p.read_text()
p.write_text(s[:s.index("pub fn font_size(")]+(here.parents[2]/"fonts/oracle/adapter/range.rs").read_text())
p=src/"layout_seam/driver.rs"
s=p.read_text()
s=s.replace("ALL.into_iter().find(|k| k.key() == key)", "ALL.get(core_k::core_refusal_named(key.as_bytes()).unwrap() as usize).copied()")
s=method(s,"LayoutRefusalKey","pub fn fix(","""match core_k::core_refusal_fix(self as u32).unwrap(){
            1=>"limit the grid to 4,096 tracks per axis",
            2=>"keep each font size at or under 3,355,443 points",
            _=>"repair the plan or launch URL, or regenerate its evaluator links"
        }""")
p.write_text(s)
p=src/"vm.rs"
s=method(p.read_text(),"Admission","pub fn count(","""let mut pair=[self.used.get(&key).copied().unwrap_or(0) as u64,
                      self.missing.get(&key).copied().unwrap_or(0) as u64];
        assert_eq!(core_k::core_admission_add(count as u64,supported,&mut pair).unwrap(),0);
        if pair[1]!=0 {self.missing.insert(key.clone(),pair[1] as usize);}
        if pair[0]!=0 {self.used.insert(key,pair[0] as usize);}""")
p.write_text(s)
# BoxStyle's style is a K row (box_style.rs): K applies the declarations and
# derives the facts; `style` holds K's answer for the crate's own tests.
p=src/"layout_seam/eligibility.rs"
values=(here.parents[2]/"style/oracle/values.rs").read_text().replace("use super::{","use crate::style_ir::{")
body=(here/"box_style.rs").read_text().replace("    /* VALUES */\n",values).replace("/* INSPECT */\n",(here/"inspect.rs").read_text())
s=section(p.read_text(),"impl BoxStyle {","fn k_rows(",body)
old="    style: ComputedStyle,\n"
assert s.count(old)==1
p.write_text(s.replace(old,old+"    k: KBox,\n"))
p=src/"vm/layout.rs"
s=p.read_text().replace("constants: alloc::collections::BTreeMap<&'a str, usize>,",
    "pool:Vec<u8>, spans:Vec<u64>, table:Vec<u32>,").replace("constants: Default::default(),",
    "pool:Vec::new(), spans:Vec::new(), table:Vec::new(),")
s=section(s,"        self.refs\n", "        Ok(())","""        if self.spans.len()>=self.table.len()/2{
            let n=self.table.len().max(4);
            self.table.try_reserve(n*2-self.table.len())?;
            self.table.resize(n*2,0);
            assert!(core_k::core_vm_reindex(&self.pool,&self.spans,&mut self.table).unwrap());
        }
        let at=self.pool.len();
        self.pool.try_reserve(text.len())?;
        self.pool.extend_from_slice(text.as_bytes());
        self.spans.push(0);
        let id=core_k::core_vm_intern(&self.pool,at as u32,self.texts.len() as u32,&mut self.spans,&mut self.table).unwrap() as usize;
        if id==self.texts.len(){
            self.texts.push(text);
        }else{
            assert!(id<self.texts.len());
            self.pool.truncate(at);
            self.spans.pop();
        }
        self.refs.push(id);
""")
p.write_text(s)
p=src/"layout_seam/env.rs"
s=method(p.read_text(),"ViewportFold","pub const fn is_vertical_split(","core_k::core_env_vertical(self.cols as u32).unwrap()")
s=s.replace("pub const fn is_vertical_split", "pub fn is_vertical_split")
s=method(s,"LayoutRegions","pub fn inset_or(","""let v=core_k::core_env_inset(self.present,region as u32,edge as u32,&safe_area.map(f32::to_bits),&k_regions(self)).unwrap();
        u32::try_from(v).ok().map(f32::from_bits)""")
s=method(s,"LayoutRegions","pub fn units(","""let mut v=[0;20];
        core_k::core_env_report(self.present,&k_regions(self),&mut v).unwrap()
            .then(||core::array::from_fn(|r|core::array::from_fn(|i|v[4*r+i] as i32)))""")
p.write_text(s)
