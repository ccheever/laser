use exact_core_plan::{vocab,BOUND_STYLE,PROPERTY_WORDS,PAGINATED};
use std::cell::Cell;
#[derive(Clone,Copy)]
enum Field {Property,HostStyle(()),Style(())}
impl Field {fn unsets_on_refusal(self)->bool{false}}
struct Plan {bits:u32,surface:&'static str,log:Cell<u64>}
impl std::fmt::Display for Plan {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str("test")}
}
#[derive(Clone,Copy)]
struct Index(u32);
struct Node {node_type:u8}
struct Binding<'a>{p:&'a Plan,written:bool,expr:()}
impl Plan {
    fn hit(&self,k:u64){self.log.set(self.log.get()*16+k);}
    fn has(&self,k:u32)->bool{self.bits&k!=0}
    fn binding(&self,_:Index)->Binding<'_>{Binding{p:self,written:true,expr:()}}
    fn node(&self,_:())->Node{Node{node_type:if self.has(64){vocab::NodeType::TextInput as u8}else{0}}}
    fn code(&self,_:())->&Self{self}
    fn field(&self)->Option<Field>{
        match (self.bits>>8)&3 {0=>None,1=>Some(Field::Property),2=>Some(Field::HostStyle(())),_=>Some(Field::Style(()))}
    }
    fn lookup(&self,n:u32)->Option<support::Lower<'_>>{
        self.hit(n.into());
        if self.bits&3!=n {return None;}
        if self.has(8){Some(support::Lower::ControlType)}else{Some(support::Lower::Normal(self))}
    }
}
mod support {
    use super::*;
    pub(super) enum Lower<'a>{Normal(&'a Plan),ControlType}
    impl Lower<'_>{
        pub(super) fn field(self,_:bool)->Option<Field>{match self{Self::Normal(p)=>p.field(),Self::ControlType=>None}}
    }
}
fn rule_of<'a>(b:&Binding<'a>,_:Option<()>)->Option<support::Lower<'a>>{b.p.lookup(1)}
fn binding_name<'a>(b:&Binding<'a>)->&'a Plan{b.p}
fn literal_value(p:&Plan,_:&Binding<'_>)->Option<()>{p.hit(6);p.has(1024).then_some(())}
mod terminal {
    use super::*;
    pub(super) fn lookup<'a>(p:&&'a Plan)->Option<support::Lower<'a>>{p.lookup(2)}
}
mod theme {
    use super::*;
    pub(super) fn lookup_extra<'a,const SELECT:u32>(_:Links<'_>,p:&&'a Plan)->Option<support::Lower<'a>>{p.lookup(3)}
    pub(super) fn contextual(l:Links<'_>)->bool{l.p.has(16)}
    pub(super) fn dynamic_control_field(p:&Plan,_:&Binding<'_>)->Option<Field>{p.hit(5);p.field()}
}
#[derive(Clone,Copy)]
struct Links<'a>{p:&'a Plan,styles:Option<Styles>}
impl Links<'_>{fn selected_columns<const SELECT:u32>(self)->Option<()>{self.p.has(32).then_some(())}}
#[derive(Clone,Copy)]
struct Styles;
impl Styles {
    fn prepare(self,p:&Plan,_:&Binding<'_>,_:bool)->Option<()>{p.hit(11);(!p.has(32768)).then_some(())}
}
mod code {
    #[derive(Default)]
    pub(super) struct Scan;
    impl Scan {
        pub(super) fn literal(&self,p:&super::Plan)->Result<(),()>{if p.has(1024){Ok(())}else{Err(())}}
    }
}
mod append {
    pub(super) fn lengths(p:&super::Plan,_:&super::Plan,_:&mut (),_:()){p.hit(8);}
}
struct Image<const DATA:bool>{deriving:(),questions:Option<&'static ()>,journal:Vec<()>,reads:()}
impl<const DATA:bool> Image<DATA> {
    fn new(_:&(),_:&())->Self{Self{deriving:(),questions:None,journal:vec![],reads:()}}
}
#[derive(Debug)]
struct Fault;
impl Fault {fn refused(&self)->bool{false}}
fn lower(p:&Plan)->Result<(),String>{p.hit(7);if p.has(8192){Err("lower".into())}else{Ok(())}}
fn evaluator<const DATA:bool>(_:&(),p:&Plan,image:&mut Image<DATA>)->Result<(),Fault>{
    assert!(image.questions.is_some());p.hit(9);image.journal.push(());
    if p.has(16384){Err(Fault)}else{Ok(())}
}
fn original<const DATA:bool,const SELECT:u32>(p:&Plan,journal:&mut Vec<()>)->Result<u64,String>{
    let links=Links{p,styles:Some(Styles)};
    let (state,changes,id)=((),(),());
    const questions:()=();
    let mut bindings=Vec::new();
    for index in [Index(0)] {include!("original_fieldboot.rs");}
    Ok(bindings.len() as u64)
}
fn selected<const DATA:bool>(p:&Plan,journal:&mut Vec<()>)->Result<u64,String>{
    match (p.has(128),p.has(4096)){
        (false,false)=>original::<DATA,BOUND_STYLE>(p,journal),
        (true,false)=>original::<DATA,{BOUND_STYLE|PROPERTY_WORDS}>(p,journal),
        (false,true)=>original::<DATA,{BOUND_STYLE|PAGINATED}>(p,journal),
        (true,true)=>original::<DATA,{BOUND_STYLE|PROPERTY_WORDS|PAGINATED}>(p,journal),
    }
}
pub(super) fn cases(){
    for i in 0u32..8192 {
        let bits=(i*40503+1337)&65535;
        let p=Plan{bits,surface:if bits&4!=0{"terminal"}else{"web"},log:Cell::new(0)};
        let mut journal=Vec::new();
        let reply=if p.has(2048){selected::<true>(&p,&mut journal)}else{selected::<false>(&p,&mut journal)};
        let status=match reply.as_ref().err().map(String::as_str){
            None=>0,Some("lower")=>7,Some("binding 0: Fault")=>9,
            Some("unrepresented style alternative for test")=>11,_=>panic!("{reply:?}"),
        };
        super::record(&format!("fieldboot_step_{}",i/256),237,"",&[],&[bits.into()],0,
            &[status,p.log.get(),journal.len() as u64,reply.unwrap_or_default()]);
    }
}
