#![allow(dead_code)]
extern crate self as exact_plan;
extern crate self as exact_plan_kernel_helpers;
use std::collections::BTreeSet;

#[derive(Copy,Clone,PartialEq)]
enum BindingKind { Prop,Style }
struct NodesId(u32);
struct BindingId(u32);
struct Binding {id:u16, kind:BindingKind, written:bool, expr:bool, link:bool}
struct Node {bindings:Vec<BindingId>}
struct Plan {node:Node,row:Binding,retained:bool,tuples:u32,region:bool}
impl Plan{
    fn node(&self,_:NodesId)->&Node{&self.node}
    fn binding(&self,_:&BindingId)->&Binding{&self.row}
    fn code(&self,expr:bool)->bool{expr}
}
mod mode {
    pub(super) fn pin(b:&super::Binding)->bool{b.id==211}
    pub(super) fn retained(p:&super::Plan)->bool{p.retained}
}
mod viewport_pointer {
    pub(super) struct Sheet(pub bool);
    impl Sheet {pub fn binding(&self,_:u32)->bool{self.0}}
}
mod projection {pub mod nodes {pub fn keep_style(_:&str,_:u16,written:bool)->bool{written}}}
mod resource {pub(super) fn link_color(_:&super::Plan,b:&super::Binding,_:&str)->bool{b.link}}
mod bytecode {pub(super) fn is_literal(_:&super::Plan,x:bool)->bool{x}}
mod bridge {pub(super) fn tuples(p:&super::Plan)->u32{p.tuples}}
mod active {pub(super) fn in_region(p:&super::Plan,_:&super::Node)->bool{p.region}}
mod census {
    pub(super) struct Sheet {pub enabled:bool}
    pub(super) struct Census {pub css_sheet:Sheet,pub split_regions:bool}
}
#[derive(PartialEq,Eq,PartialOrd,Ord)]
struct StyleId(u32);
impl StyleId {fn from_bit(v:u32)->Option<Self>{(v<256).then_some(Self(v))}}

fn main() {
    for id in [6,211,255,256] {
        for bits in 0..32 {
            for (changing,window,tuples) in [(0,0,1),(1,0,1),(0,1,1),(0,0,2)] {
                let row=Binding{id, kind:if bits&1!=0{BindingKind::Style}else{BindingKind::Prop},
                    written:bits&2!=0,link:bits&8!=0,expr:bits&16!=0};
                let plan=Plan{node:Node{bindings:vec![BindingId(0)]},row,
                    retained:changing!=0||window!=0,tuples,region:bits&16!=0};
                let pointer=viewport_pointer::Sheet(bits&4!=0);
                let full=can_hoist_site(&plan,0,"a",&pointer);
                let prefix=can_hoist_prefix(&plan,0,"a",&pointer);
                let dynamic=dynamic_style_ids(&plan,0,"a",&pointer);
                assert!(!(full && prefix));
                let c=census::Census{css_sheet:census::Sheet{enabled:bits&2!=0},split_regions:bits&8!=0};
                let share=can_share_class(&plan,NodesId(0),&c);
                println!("{} {changing} {window} {tuples} {} {} {share}",
                    (bits<<16)|u32::from(id),u32::from(full)+2*u32::from(prefix),!dynamic.is_empty());
            }
        }
    }
}
