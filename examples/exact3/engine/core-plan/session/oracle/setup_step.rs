use exact_core_plan::{Counts,BORDERS,MOUNTED_STYLE};
use exact_plan::BindingKind;
#[derive(Clone,Copy)]
struct Style {borders:Option<()>,insets:Option<fn(&mut Core,())>,font_math:Option<()>}
#[derive(Clone,Copy)]
struct Links {styles:Option<Style>,opcodes:fn(&str)->bool}
struct Sample {points:()}
struct Core(u64);
impl Core {
    fn mark(&mut self,n:u64){self.0=self.0*16+n;}
    fn link_font_calculations(&mut self,_:(),_:()){self.mark(4);}
}
mod exact_core {pub(super) mod layout_seam {
    pub(in super::super) fn enable_layout_env(core:&mut super::super::Core,_:()){core.mark(2);}
}}
struct Binding {kind:BindingKind}
struct Node {bindings:Vec<Binding>}
#[derive(Default)]
struct Plan {
    slots:Vec<()>,component_defs:Vec<()>,component_uses:Vec<()>,resources:Vec<()>,
    derives:Vec<()>,timers:Vec<()>,regions:Vec<()>,actions:Vec<()>,nodes:Vec<Node>,
}
impl Plan {
    fn node(&self,i:usize)->&Node{&self.nodes[i]}
    fn binding<'a>(&self,b:&'a Binding)->&'a Binding{b}
}
struct Session {core:Core,styles:Option<bool>,plan:Plan}
mod baked {
    pub(super) fn mount_operands(_:&super::Plan,_:super::Links,stateful:bool)->Option<bool>{Some(stateful)}
}
include!("original_setup_selection.rs");
fn original<const SELECT:u32>(bits:u32,key:&str,kinds:&[u8])->[u64;4]{
    let mut usage=Counts::default();
    usage.insert(key.into(),0);
    let used=&usage;
    let mut session=Session{core:Core(0),styles:None,plan:Plan::default()};
    session.plan.nodes.push(Node{bindings:kinds.iter().map(|&kind|Binding{kind:if kind==0{BindingKind::Prop}else{BindingKind::Style}}).collect()});
    if bits&128!=0 {session.plan.slots.push(());}
    let p=&session.plan;
    let links=Links{
        styles:Some(Style{
            borders:(bits&1!=0).then_some(()),
            insets:(bits&2!=0).then_some(|c,_|c.mark(3)),
            font_math:(bits&8!=0).then_some(()),
        }),
        opcodes:|op|matches!(op,"Str"|"Number"|"Return"|"LoadSlot"),
    };
    let initial_env=(bits&4!=0).then_some(());
    let insets=();
    let viewport_sample=Sample{points:()};
    let order=[0];
    let i=0;
    include!("original_setup.rs")
}
pub(super) fn cases(){
    for bits in 0u32..256 {
        let n=if bits&64!=0 {33}else{(bits%7) as usize};
        let kinds:Vec<_>=(0..n).map(|i|u8::from(i+1<n || bits&1==0)).collect();
        for key in ["prop.text","prop.","prop.font","opcode.Number","opcode.Str","opcode.Return","opcode.LoadSlot","opcode.Missing","other"] {
            let (select,out)=match (bits&16!=0,bits&32!=0){
                (false,false)=>(0,original::<0>(bits,key,&kinds)),
                (true,false)=>(BORDERS,original::<BORDERS>(bits,key,&kinds)),
                (false,true)=>(MOUNTED_STYLE,original::<MOUNTED_STYLE>(bits,key,&kinds)),
                (true,true)=>(BORDERS|MOUNTED_STYLE,original::<{BORDERS|MOUNTED_STYLE}>(bits,key,&kinds)),
            };
            let mut raw=kinds.clone();raw.extend_from_slice(key.as_bytes());
            super::record_bytes(&format!("setup_step_{}",bits/16),246,&raw,&[],
                &[bits.into(),select.into(),n as u64,u64::from(key=="opcode.LoadSlot")],0,&out);
        }
    }
}
