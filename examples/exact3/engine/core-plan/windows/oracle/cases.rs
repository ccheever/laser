#![allow(dead_code,unused_imports)]
extern crate alloc;
use exact_core::{CoreFault,SlotId,keyed::tree::Node,scene_delta::Field};
use exact_core_plan::{carried_kind,vocab};
use exact_plan::{Value,strings::MAX_STRING};
use std::{rc::Rc,cell::RefCell,collections::BTreeSet,ops::Range};
use lists::index::{SizeIndex,IndexError};
mod lists {
    pub use exact_core_plan::lists::VIEW;
    pub mod index {include!("geometry.rs");}
}
mod nodes;
mod invalidation;
enum Trap{ValueTooLarge{pc:u32}}
enum ReadSite{Region(u32)}
impl Trap{fn at(self,_:ReadSite)->Self{self}}
struct Site {region:u32}
#[derive(Clone)]
struct Keyed {identity:String,code:u64}
struct Mounted {child:Child}
struct Options {estimate:f64,margin:Margin}
struct Margin;
impl Margin {fn resolve(&self,_:f64)->[f64;2]{[0.;2]}}
struct List{
    items:Vec<Keyed>,prefix:Vec<Keyed>,suffix:Vec<Keyed>,fresh:Vec<(usize,Keyed)>,
    staged_prefix:Vec<Keyed>,staged_suffix:Vec<Keyed>,staged_pop_front:usize,staged_pop_back:usize,
    site:Site,index:Rc<RefCell<SizeIndex>>,offset:f64,jump_buffer:Option<JumpBuffer>,
    lead_mult:[f64;2],mounted:Vec<Mounted>,options:Options,start_armed:bool,edge_armed:bool,
}
include!("original.rs");
fn emit(op:u32,x:&[u64],y:&[u64]){println!("{op}\t{x:?}\t{y:?}");}
fn band(r:&Range<usize>)->u64{((r.start as u64)<<32)|r.end as u64}
fn setup()->List{
    let rows=|code:u64,len| (0..len).map(|i|Keyed{identity:format!("s:λ/{i}"),code:(code<<32)|i}).collect();
    let mut index=SizeIndex::new(5.).unwrap();
    index.replace_keys((0..200).map(|i|Rc::from(i.to_string())).collect(),None).unwrap();
    let token=index.measurement_token_at(100).unwrap();
    index.set_measured_height_at(100,token,0.).unwrap();
    List{items:rows(3,3),prefix:rows(2,3),suffix:rows(4,4),staged_prefix:rows(1,2),staged_suffix:rows(5,2),
        fresh:vec![],staged_pop_front:1,staged_pop_back:2,site:Site{region:9},index:Rc::new(RefCell::new(index)),
        offset:0.,jump_buffer:None,lead_mult:[1.5,2.],mounted:vec![],options:Options{estimate:5.,margin:Margin},
        start_armed:true,edge_armed:true}
}
fn views(list:&List) {
    for child in [Child::Row(0),Child::Row(list.len()-1),Child::Space(0,0.),Child::Space(12,42.5),Child::Space(u32::MAX as usize,-0.)] {
        let (space,i,h)=match child {Child::Space(i,h)=>(1,i,h.to_bits()), Child::Row(i)=>(0,i,0)};
        let kids=if i==0 {vec![nodes::view(list,Child::Space(0,0.),vec![])]}else{vec![]};
        let input=[space,i as u64,list.len() as u64,kids.len() as u64,h];
        let node=nodes::view(list,child,kids);
        assert!(node.row.text.is_none()&&node.row.test_id.is_none());
        let mut fields=vec![node.declaration as u64,node.kind as u64,node.children.len() as u64,node.fields.len() as u64];
        let mut text=vec![];
        for (field,value) in node.fields {
            let id=match field {
                Field::Style(id,true)=>65536+id.0 as u64,
                Field::Column(id,k)=>131072+id as u64+((k as u64)<<24),
                Field::Role=>196608,_=>unreachable!()
            };
            let pair=match value.unwrap() {
                Value::Number(n)=>[0,n.to_bits()],Value::Bool(b)=>[1,b as u64],
                v if matches!(field,Field::Column(..))=>{assert_eq!(v.as_str(),Some(list.row(i).identity.as_str()));[3,i as u64]},
                v=>{let start=text.len();text.extend_from_slice(v.as_str().unwrap().as_bytes());[2,((start<<8)|text.len()) as u64]}
            };
            fields.push(id);
            fields.extend(pair);
        }
        let mut x=input.to_vec();
        x.push(fields.len() as u64);
        x.push(text.len() as u64);
        if space==0 {x.extend(list.row(i).identity.bytes().map(u64::from))}
        fields.extend(text.iter().copied().map(u64::from));
        fields.extend(node.row.key.bytes().map(u64::from));
        emit(1,&x,&fields);
    }
}
fn geometry(l:&mut List) {
    let idx=l.index.clone();
    let index=idx.borrow();
    for slots in SLOTS {
        l.mounted=(0..slots).map(|i|Mounted{child:Child::Row(i)}).collect();
        for offset in OFFSETS {
            l.offset=offset;
            for jump in 0..3 {
                if jump<2 && slots!=30 {continue}
                l.jump_buffer=match jump{0=>None,1=>Some(JumpBuffer::Fixed),_=>Some(JumpBuffer::ShiftAtEdges)};
                let w=l.row_window(&index,100.).unwrap();
                let mut y=vec![band(&w.overscan),w.segments.len() as u64];
                y.extend(w.segments.iter().map(band));
                emit(5,&[slots as u64,offset.to_bits(),jump],&y);
            }
        }
    }
    drop(index);
    l.jump_buffer=None;
    for at in [0.,450.,895.] {
        l.offset=at;
        for flags in 0..4 {
            l.start_armed=flags&1!=0;l.edge_armed=flags&2!=0;
            let w=l.feedback(100.,(0.,995.),true,true).unwrap();
            let result=l.start_armed as u64|(l.edge_armed as u64)<<1|(w.reached_start as u64)<<2|(w.reached as u64)<<3|(w.measured as u64)<<4;
            emit(6,&[flags,at.to_bits()],&[result,w.offset.to_bits(),w.maximum.to_bits()]);
        }
    }
}
fn main(){
    invalidation::cases();
    let mut list=setup();
    views(&list);
    for i in 0..=list.len()+1 {
        emit(2,&[i as u64],&[list.get_row(i).map_or(0,|k|k.code)]);
    }
    for (a,b) in CHARGES {
        let result=list.charge_row(a,b,MAX_STRING);
        emit(3,&[a as u64,b as u64],&[result.is_ok() as u64,result.unwrap_or_default() as u64]);
    }
    for &(outer,windows) in &[(0,0),(1,5),(0,MAX_STRING),(17,MAX_STRING-17),(0,usize::MAX)] {
        for n in [0,1,5,MAX_STRING,usize::MAX] {
            for op in 0..3 {
                let mut b=Budget{outer,windows};
                let status=match op {0=>b.check(0).is_err() as u64,1=>b.charge(n,0).is_err() as u64,
                    _=>if b.remove(n).is_err(){2}else{b.check(0).is_err() as u64}};
                let mut y=vec![status,b.windows as u64];
                if status!=2{y.extend([b.remaining() as u64,b.remaining_for_outer() as u64])}
                emit(4,&[outer as u64,windows as u64,op,n as u64],&y);
            }
        }
    }
    geometry(&mut list);
    for (a,b) in [("","/0"),("a","a"),("a","ab/c"),("λ","λ/a"),("a","b/"),("abc","a")]{
        let mut x=vec![a.len() as u64];x.extend(a.bytes().chain(b.bytes()).map(u64::from));
        emit(7,&x,&[below(a,b) as u64]);
    }
    for (a,b) in [(0,0),(1,0),(0,1),(1,u32::MAX),(u32::MAX,42)]{
        emit(8,&[(a as u64)|((b as u64)<<32)],&[slot_key(SlotId{slot:a,generation:b})]);
    }
    for x in 0..8 {
        for y in 0..8 {
            let cells=|bits:u64|(0..3).filter(|i|bits&(1<<i)!=0).collect::<BTreeSet<usize>>();
            let mut reads=cells(x);
            let style=Style{reads:cells(y)};
            let cell=include!("exclusive.rs");
            let mut result=vec![cell.unwrap_or(u32::MAX as usize) as u64];
            result.extend(reads.into_iter().map(|n|n as u64));
            emit(9,&[x,y],&result);
        }
    }
}
struct Style{reads:BTreeSet<usize>}
