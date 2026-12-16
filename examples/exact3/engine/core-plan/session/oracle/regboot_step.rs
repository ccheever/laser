use std::{cell::Cell,collections::BTreeSet};
use exact_core_plan::{LISTS,IMAGES,WINDOWS};
struct Node {node_type:u8}
struct Plan {nodes:Vec<Node>,bits:u32,calls:Cell<u64>}
impl Plan {
    fn mark(&self,x:u64){self.calls.set(self.calls.get()*16+x);}
    fn has(&self,bit:u32)->bool {self.bits&bit!=0}
}
#[derive(Clone,Copy)]
struct Links {
    property_mask:u32,regions:Option<RegionLinks>,style_column:Option<()>,styles:(),contextual:bool,
}
impl Links {fn selected_columns<const SELECT:u32>(self){}}
include!("original_regboot_links.rs");
fn check<const LISTS:bool,const SELECT:u32>()->u32{if LISTS{2}else{1}}
#[derive(Clone,Copy)]
struct RegionLinks {
    shape:fn()->u32, kept:Option<Kept>, lower:fn(&Plan,(),(),(),Option<regions::RegionTemplate>)->Result<Box<&Plan>,String>,
    direct:bool,
}
#[derive(Clone,Copy)]
struct Kept {rows:fn(&&Plan)->Option<()>,fns:Reads}
#[derive(Clone,Copy)]
struct Reads {reads_index:fn(&Plan)->bool}
mod regions {
    pub type RegionTemplate=fn()->u32;
    pub fn shape<const LISTS:bool,const SELECT:u32>()->u32{super::check::<LISTS,SELECT>()}
}
mod theme {pub(super) fn contextual(l:super::Links)->bool {l.contextual}}
mod tabs {
    pub(super) fn window_link(p:&super::Plan)->Option<()> {p.mark(3);p.has(32).then_some(())}
}
mod lists {
    use super::*;
    pub(super) fn window_regions(p:&Plan,_:bool)->impl Iterator<Item=(u32,())> {
        p.mark(7);p.has(256).then_some((0,())).into_iter()
    }
    pub(super) fn fallback_eager(p:&Plan,_:())->bool {p.mark(4);p.has(16)}
    pub(super) mod cells {
        use super::*;
        pub(in super::super) fn select<'a>(p:&Plan,_:(),l:RegionLinks,b:Box<&'a Plan>)->(RegionLinks,Box<&'a Plan>){
            p.mark(2);(l,b)
        }
        pub(in super::super) fn authored<'a>(p:&&'a Plan)->&'a Plan {p}
    }
}
mod list {
    pub(super) fn select(p:&super::Plan,_:(),mut l:super::RegionLinks)->super::RegionLinks{
        p.mark(5);l.direct=true;l
    }
}
fn windowed_parent<const SELECT:u32>(p:&Plan,_:())->bool {SELECT&WINDOWS!=0 && p.has(8)}
struct Windows;
impl Windows {fn new(_:BTreeSet<u32>,_:u32,_:Option<()>)->Self{Self}}
struct State {graph:Graph}
struct Graph;
impl Graph {fn clock_source(&self)->u32{0}}
struct Image<const DATA:bool>{questions:Option<&'static ()>}
impl<const DATA:bool> Image<DATA> {fn new(_:&State,_:&())->Self{Self{questions:None}}}
fn lower_region(p:&Plan,_:(),_:(),_:(),t:Option<regions::RegionTemplate>)->Result<Box<&Plan>,String>{
    p.mark(1);p.mark(t.map_or(0,|f|f() as u64));
    Ok(Box::new(p))
}
fn original<const SELECT:u32>(p:&Plan,mut links:Links)->Result<[u64;5],String>{
    let state=State{graph:Graph};
    let (parent,lower,changes)=((),(),());
    const DATA:bool=true;
    const questions:()=();
    include!("original_regboot_mount.rs")
}
fn case<const SELECT:u32>(bits:u32,mask:u32){
    let p=Plan{nodes:vec![Node{node_type:1},Node{node_type:if bits&2!=0{exact_core_plan::vocab::NodeType::List as u8}else{5}}],bits,calls:Cell::new(0)};
    let kept=p.has(64).then_some(Kept{
        rows:|p| {p.mark(6);p.has(128).then_some(())},
        fns:Reads{reads_index:|p|{p.mark(8);p.has(512)}},
    });
    let link=RegionLinks{shape:||0,kept,lower:lower_region,direct:false};
    let links=Links{property_mask:mask,regions:p.has(1).then_some(link),style_column:Some(()),styles:(),contextual:p.has(4)};
    let result=original::<SELECT>(&p,links);
    let status=if let Err(e)=&result {assert_eq!(e,"link the declared region");1}else{0};
    let [shape,direct,keyed,windows,positions]=result.unwrap_or_default();
    super::record(&format!("regboot_step_{SELECT}_{}",bits/256),236,"",&[],&[SELECT.into(),mask.into(),bits.into()],0,
        &[status,p.calls.get(),shape,direct,keyed,windows,positions]);
}
pub(super) fn cases(){
    for bits in 0..1024 {
        for mask in [0,LISTS,IMAGES,LISTS|IMAGES] {
            if bits&1==0 && bits>=16 {continue;}
            case::<0>(bits,mask);
            case::<LISTS>(bits,mask);
            case::<{IMAGES|WINDOWS}>(bits,mask);
            case::<{IMAGES|WINDOWS|LISTS}>(bits,mask);
        }
    }
}
