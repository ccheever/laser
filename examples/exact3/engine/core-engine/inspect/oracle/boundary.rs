// Feed the unmodified canonical.rs synthetic reader facts, including
// widths that cannot be materialised as actual queues in an engine.
mod exact_core_plan {
    pub struct CanonicalPlanOptions {
        pub include_raw_epoch_seed:bool,
        pub omit_first_slot_seed:bool,
        pub omit_cached_resources_seed:bool,
        pub force_opaque_seed:bool,
        pub quadratic_rescan_seed:bool,
    }
}
#[path="canonical.rs"] mod canonical;
use canonical::*;
use std::collections::BTreeMap;
struct Size(usize);
impl Size { fn len(&self)->usize { self.0 } fn is_empty(&self)->bool { self.0==0 } }
struct Fold { posture:u8,cols:u8,rows:u8,separating:bool }
struct Regions { present:bool }
struct Window {
    fold:Fold, regions:Regions, keyboard_height:f32, rooted:bool, back_to_first_tab:bool,
    intents:Size,surface_messages:Size
}
impl Window {fn layout_env(&self)->&Self { self }}
struct Scene(bool,bool,bool);
impl Scene {fn canonical_stamp(&self)->(bool,bool,bool){ (self.0,self.1,self.2) }}
struct Sites {roots:()}
struct View { generation:u32, scene:Scene, sites:Sites }
struct Session;
impl Session {
    fn canonical_encode(&self,_:&(),o:exact_core_plan::CanonicalPlanOptions,bytes:&mut Vec<u8>,
        _: &mut Vec<&'static str>,_: &mut Vec<&'static str>,work:&mut usize)
        ->(BTreeMap<u64,u64>,BTreeMap<u64,u64>) {
        bytes.push(32 | o.include_raw_epoch_seed as u8 | (o.omit_first_slot_seed as u8)<<1
            | (o.omit_cached_resources_seed as u8)<<2 | (o.force_opaque_seed as u8)<<3
            | (o.quadratic_rescan_seed as u8)<<4);
        *work+=17;
        Default::default()
    }
}
struct CoreEngine { width:f32,height:f32,font:f32,url:String,window:Window,view:View,
    session:Option<Session>,queue:Size,turn:u64 }
impl CoreEngine {
    fn current_viewport(&self)->&Self{self}
    fn next_turn_index(&self)->u64{self.turn}
}
fn main(){
    let mut x=0x5eeda17e_u64;
    for n in 0..36u32 {
        x=x.wrapping_mul(6364136223846793005).wrapping_add(1);
        let b=|i:u32| (n>>i)&1!=0;
        let width=x as u32;
        let height=(x>>32) as u32;
        let font=if b(0){0x80000000}else{0x7fc01234};
        let url=["", "/abc", "/α🐈","a\0b"][n as usize%4];
        let posture=(n*7) as u8;
        let cols=(n%4) as u8;
        let rows=(n*5) as u8;
        let keyboard=width^height;
        let opened=!b(2);
        let queue=if b(0){0}else if b(3){1}else{16};
        // The extra cases force opposite acknowledgement and input stamps
        // with both flight states, while the stamp relation is present.
        let (acked,stamp,flight)=if n<32 {(b(1),b(0),b(4))} else {(b(0),!b(0),b(1))};
        let e=CoreEngine {
            width:f32::from_bits(width),height:f32::from_bits(height),font:f32::from_bits(font),
            url:url.into(),session:opened.then_some(Session),queue:Size(queue),turn:x,
            window:Window{fold:Fold{posture,cols,rows,separating:b(3)},regions:Regions{present:b(4)},
                keyboard_height:f32::from_bits(keyboard),rooted:b(1),back_to_first_tab:b(3),
                intents:Size(x as usize),surface_messages:Size(u64::MAX as usize)},
            view:View{generation:width,scene:Scene(acked,flight,stamp),sites:Sites{roots:()}}
        };
        let flags=if n<32 {(n*19)%64} else {n&1};
        let c=e.canonical(CanonicalCoreOptions{
            include_raw_epoch_seed:flags&1!=0,omit_stamp_relation_seed:flags&2!=0,
            omit_first_slot_seed:flags&4!=0,omit_cached_resources_seed:flags&8!=0,
            force_opaque_seed:flags&16!=0,quadratic_rescan_seed:flags&32!=0
        });
        let hex=|s:&[u8]| s.iter().map(|b|format!("{b:02x}")).collect::<String>();
        let plan=if opened {c.bytes[36+url.len()]} else {0};
        println!("image\t{flags} {width} {height} {font} {} {posture} {cols} {rows} {} {} {keyboard} {} {} {opened} {} {} {width} {x} {} {} {} {} {queue} {x} {}\t{plan}\t{}\t{}\t{}\t{}\t{}",
            hex(url.as_bytes()),b(3),b(4),b(1),b(3),if opened{format!("{plan:02x}")}else{String::new()},
            if opened{17}else{0},cfg!(exact_native),acked,flight,stamp,u64::MAX,
            hex(&c.bytes),c.work_items,c.work_bytes,c.boundary_violations.join(","),c.opaque.join(","));
    }
}
