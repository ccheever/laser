use std::cell::Cell;
use exact_core::style_ir::{StylePropId as P,StyleOperand,StyleValue};

const DATA:bool=true;
const SELECT:u32=0;
#[derive(PartialEq)]
enum BindingKind { Style,Other }
#[derive(Clone,Copy)]
struct Id(u32);
struct Node { bindings:Vec<Id> }
#[derive(Clone,Copy)]
struct Code {mask:u64,id:u32}
struct Binding { kind:BindingKind,expr:Code,written:bool }
struct Plan { surface:&'static str, masks:[u64;6], nodes:Cell<u64>, reads:Cell<u64>, lower:Cell<u64> }
impl Plan {
    fn node(&self,i:u32)->Node {
        self.nodes.set(self.nodes.get()*10+i as u64);
        Node{bindings:match i {1=>(0..3).map(Id).collect(),2=>vec![],3=>(3..6).map(Id).collect(),_=>unreachable!()}}
    }
    fn binding(&self,id:&Id)->Binding{
        let mask=self.masks[id.0 as usize];
        self.reads.set(self.reads.get()*10+id.0 as u64+1);
        Binding{kind:if mask&1!=0 {BindingKind::Style}else{BindingKind::Other},expr:Code{mask,id:id.0},written:true}
    }
    fn code(&self,c:Code)->Code{c}
}
#[derive(Clone,Copy)]
struct Rule(u64);
impl Rule {
    fn field(self,_:bool)->Option<Field>{(self.0&64!=0).then_some(Field)}
    fn style(self)->Option<P>{
        if self.0&16!=0 {Some(P::DISPLAY)}else if self.0&32!=0 {Some(P::GRID_COLUMNS)}else{None}
    }
}
#[derive(Clone,Copy)]
struct Field;
impl Field { fn unsets_on_refusal(self)->bool{false} }
fn rule_of(b:&Binding,_:())->Option<Rule>{(b.expr.mask&2!=0).then_some(Rule(b.expr.mask))}
fn binding_name(b:&Binding)->u64{b.expr.mask}
mod terminal {
    pub(super) fn lookup(name:&u64)->Option<super::Rule>{(name&4!=0).then_some(super::Rule(*name))}
}
mod code {
    #[derive(Default)]
    pub(super) struct Scan;
    impl Scan {
        pub(super) fn literal(&self,c:super::Code)->Result<u32,()>{
            if c.mask&8!=0 {Ok(c.id+1)}else{Err(())}
        }
    }
}
struct Image<const D:bool>{context:u32}
impl<const D:bool> Image<D>{fn new(_:&(),_:&())->Self{Self{context:0}}}
#[derive(Debug)]
struct Fault;
impl Fault {fn refused(&self)->bool{false}}
fn eval(c:&Code,_:&Plan,image:&mut Image<true>)->Result<u32,Fault>{Ok(10*image.context+c.id+1)}
#[derive(Clone,Copy)]
struct Theme {themed:fn(&Plan,Field,u32)->u32}
#[derive(Clone,Copy)]
struct Links{theme:Option<Theme>}
impl Links{fn selected_columns<const S:u32>(&self){}}
mod translate {
    use super::*;
    #[allow(dead_code)]
    pub(super) enum Binding {Style(u32,StyleValue),Linked(u32,StyleValue),Clear(u32),Other}
    pub(super) fn binding<const S:u32>(_:&Plan,_:&super::Binding,_:Rule,id:u32,_:Links)->Option<Binding>{
        Some(Binding::Style(id,StyleValue::Length(id as i32)))
    }
}
struct Session { state:Option<()> }
impl Session {
    fn scan(&self,p:&Plan,linked:bool,out:&mut [u64;6])->Result<(),String>{
        let mounted_slots=[(1,1,None),(2,2,None),(3,3,Some(1u32))];
        let links=Links{theme:None};
        let run=linked.then_some(eval);
        let lower=|c:Code|{
            p.lower.set(p.lower.get()*10+c.id as u64+1);
            if c.mask&128!=0 {Err((c.id+1).to_string())}else{Ok(c)}
        };
        let changes=();
        let mut updates:Vec<(u32,u32,Option<StyleOperand>)>=Vec::new();
        let mut dynamic:Vec<(u32,Field,Option<u32>)>=Vec::new();
        include!("original_design_scan.rs");
        for (slot,id,_) in updates {out[3]=out[3]*100+u64::from(slot*10+id);}
        for (slot,_,v) in dynamic {out[4]=out[4]*100+u64::from(slot*10+v.unwrap());}
        Ok(())
    }
}
pub fn cases(){
    let mut seed=0x789ce20c3321u64;
    for i in 0..2048 {
        let flags=i%8;
        let mut masks=[0;6];
        masks.fill_with(||{
            seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let mut mask=seed>>56;
            if i>=1024 {mask=(mask&135)|65;}
            mask
        });
        let p=Plan{surface:if flags&1!=0 {"terminal"}else{"html"},masks,
            nodes:Cell::new(0),reads:Cell::new(0),lower:Cell::new(0)};
        let mut out=[0;6];
        let s=Session{state:(flags&2!=0).then_some(())};
        let result=s.scan(&p,flags&4!=0,&mut out);
        out[0]=p.nodes.get();out[1]=p.reads.get();out[2]=p.lower.get();
        out[5]=result.err().map_or(0,|s|s.parse().unwrap());
        super::record(&format!("design_scan_{}",i/128),226,"",&masks,&[flags],0,&out);
    }
}
