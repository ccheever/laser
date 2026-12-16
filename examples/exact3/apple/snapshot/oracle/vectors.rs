use exact_apple_session::*;
use exact_scene::{Revision, Producer, Tables, Item, Node, Kind, Role, Host};
use serde_json::json;
use std::{ffi::c_void,ptr};
include!("projection.inc");
include!("snapshot_cases.inc");
extern "C" {
    fn exact_snapshot_observe(raw:*const c_void,p:*const u8,n:usize,out:*mut u8,cap:usize)->usize;
}
unsafe extern "C" fn emit_foreign(_ctx:*mut c_void, row:*const ExactReorderRow, text:*const u8, n:usize) {
    let r=&*row;
    let payload=if n==0 { &[][..] } else {std::slice::from_raw_parts(text,n)};
    println!("{}",json!(["foreign",[r.node,r.role,r.parent_list,r.row_node,r.flags,r.index,r.id_len,
        r.row_y.to_bits(),r.row_height.to_bits()],payload]));
}
fn sample(turns:&[Revision],ids:&[u32]) {
    unsafe {
        let h=exact_snapshot_create();
        for (step,r) in turns.iter().enumerate() {
            let (wire,rects,roles,removed)=columns(r);
            #[cfg(not(exact_scene_admission))]
            let ok=exact_snapshot_apply(h,(r as *const Revision).cast());
            #[cfg(exact_scene_admission)]
            let mut work=[0usize;2];
            #[cfg(exact_scene_admission)]
            let ok=exact_snapshot_apply_measured(h,(r as *const Revision).cast(),work.as_mut_ptr());
            let mut n=0;
            let error=exact_snapshot_error(h,&mut n);
            let reason=String::from_utf8_lossy(std::slice::from_raw_parts(error,n));
            let all=exact_snapshot_all(h,&mut n);
            let all=std::slice::from_raw_parts(all,n).to_vec();
            let live=exact_snapshot_order(h,&mut n);
            let reading=std::slice::from_raw_parts(live,n).to_vec();
            assert_eq!(live,exact_snapshot_order(h,&mut n));
            assert_eq!(n,reading.len());
            #[cfg(exact_scene_admission)]
            println!("{}",json!(["measured",ok,work,all.len(),reading.len()]));
            let hidden:Vec<_>=all.iter().copied().filter(|id|exact_snapshot_inert(h,*id)).collect();
            let mut observations=vec![];
            for &id in ids {
                let mut x=0.0;
                let mut y=0.0;
                exact_snapshot_scroll_extent(h,id,&mut x,&mut y);
                let children=exact_snapshot_children(h,id,&mut n);
                let children=std::slice::from_raw_parts(children,n);
                observations.push(json!([id,exact_snapshot_parent(h,id),exact_snapshot_place(h,id),
                    x.to_bits(),y.to_bits(),children,exact_snapshot_node_table_mask(h,id)]));
            }
            println!("{}",json!(["turn",step,wire,rects,roles,removed,ok,reason,all,observations,exact_snapshot_has_modal(h),reading,hidden]));
        }
        exact_snapshot_free(h);
    }
}
fn geometry(){
    let mut seed=0x51073u32;
    for i in 0..18 {
        let mut next=|| {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); ((seed>>20) as i32-2048) as f32/8.0};
        let mut t=Tables {roots:vec![17],..Default::default()};
        for id in [17,0,u32::MAX,8] {
            let children=match id {17=>vec![0,8],0=>vec![u32::MAX],_=>vec![]};
            let flags=if id==17 || (id==0 && i%2==0) {exact_scene::flag::SCROLLS} else {0};
            let node=Node {node:id,generation:1,flags,x:next(),y:next(),width:next().abs(),height:next().abs(),..Default::default()};
            t.items.push(Item{node,children});
        }
        if i==3 {
            t.sides.roles.insert(0,(exact_scene::Authored::new(0,Role::Alertdialog as u32,0,0),String::new()));
        }
        let r=Producer::new(1,1).unwrap().walked(t).unwrap().unwrap();
        sample(&[r],&[17,0,u32::MAX,8,33]);
    }
}
fn retained(){
    use exact_scene::{Acknowledgement,Authored};
    let mut producer=Producer::new(1,1).unwrap();
    let mut frames=vec![];
    for phase in 0..4 {
        let mut t=Tables{roots:vec![5],..Default::default()};
        for (id,children) in [(5,vec![9,10]),(9,vec![]),(10,vec![])] {
            let x=if id==10 { (phase*5) as f32 } else {-3.};
            let node=Node{node:id,generation:1,x,y:6.,width:13.,height:17.,..Default::default()};
            t.items.push(Item{node,children});
        }
        if phase<2 {
            t.sides.roles.insert(9,(Authored::new(9,Role::Alertdialog as u32,0,0),String::new()));
        }
        let r=producer.walked(t).unwrap().unwrap();
        producer.acknowledge(&Acknowledgement::new(1,r.header.revision,1)).unwrap();
        frames.push(r);
    }
    sample(&frames,&[5,9,10]);
    let mut empty=Revision::default();
    empty.header=exact_scene::Header{session:1,generation:1,revision:1,schema:exact_scene::SCHEMA,
        whole:1,tables:1,..Default::default()};
    sample(&[empty],&[0]);
}
fn points(clipped:bool){
    let mut t=Tables{roots:vec![9],..Default::default()};
    let flags=exact_scene::flag::SCROLLS;
    for (id,x,y,children) in [(9,0.5,-3.0,vec![0]),(0,-8.,1.5,vec![1]),(1,12.,32.,vec![])] {
        let node=Node{node:id,generation:1,x,y,width:32.5,height:16.,flags,..Default::default()};
        t.items.push(Item{node,children});
    }
    let mut clips=vec![];
    if clipped {
        let clip=exact_scene::ClipRect {node:0,x:2.25,y:-1.5,width:20.,height:7.25};
        clips.push([clip.node,clip.x.to_bits(),clip.y.to_bits(),clip.width.to_bits(),clip.height.to_bits()]);
        t.sides.clips.insert(0,(clip,String::new()));
    }
    let r=Producer::new(1,1).unwrap().walked(t).unwrap().unwrap();
    unsafe {
        let h=exact_snapshot_create();
        assert!(exact_snapshot_apply(h,(&r as *const Revision).cast()));
        let offsets=br#"{"9":[-1.5,2.25],"0":[4,6]}"#;
        let mut bytes=vec![0x55;2];
        let length=exact_snapshot_observe(h,offsets.as_ptr(),offsets.len(),bytes.as_mut_ptr(),bytes.len());
        assert_eq!(bytes,[0x55;2]);
        bytes.resize(length,0);
        assert_eq!(exact_snapshot_observe(h,offsets.as_ptr(),offsets.len(),bytes.as_mut_ptr(),bytes.len()),length);
        let value:serde_json::Value=serde_json::from_slice(&bytes).unwrap();
        let points:Vec<_>=value["points"].as_array().unwrap().iter().map(|p|
           [(p[0].as_f64().unwrap() as f32).to_bits(),(p[1].as_f64().unwrap() as f32).to_bits()]).collect();
        let (wire,rects,_,_)=columns(&r);
        println!("{}",json!(["points",wire,rects,[[9u32,(-1.5f32).to_bits(),2.25f32.to_bits()],[0,4f32.to_bits(),6f32.to_bits()]],points,length,clips,bytes.iter().fold(0u64,|v,b| v.wrapping_mul(257).wrapping_add(*b as u64))]));
        exact_snapshot_free(h);
    }
}
fn covered() {
    let mut t=Tables{roots:vec![17,8],..Default::default()};
    for (id,children) in [(17,vec![0]),(0,vec![u32::MAX]),(u32::MAX,vec![]),(8,vec![])] {
        let flags=if id==0 {exact_scene::flag::AUTHOREDINERT} else {0};
        let node=Node{node:id,generation:1,flags,..Default::default()};
        t.items.push(Item{node,children});
    }
    let r=Producer::new(1,1).unwrap().walked(t).unwrap().unwrap();
    sample(&[r],&[17,0,u32::MAX,8]);
}
fn accessibility(mode:u32) {
    let ids=[17,0,u32::MAX,8,42];
    let mut t=Tables{roots:ids.to_vec(),..Default::default()};
    for (index,id) in ids.into_iter().enumerate() {
        let flags=if id==8 { exact_scene::flag::AUTHOREDINERT } else { 0 };
        let node=Node{node:id,generation:1,flags,..Default::default()};
        t.items.push(Item{node,children:vec![]});
        let role=if mode==1 || (mode==0 && (index==0 || index==4)) {
            Role::None
        } else { Role::Heading };
        t.sides.roles.insert(u64::from(id),(exact_scene::Authored::new(id,role as u32,0,0),String::new()));
    }
    let r=Producer::new(1,1).unwrap().walked(t).unwrap().unwrap();
    let mut scene=exact_scene::Snapshot::default();
    scene.apply(&r).unwrap();
    let order=scene.reading_order();
    let roles:Vec<_>=order.iter().map(|&id|scene.role(id).map_or(u32::MAX,|v|v as u32)).collect();
    unsafe {
        let h=exact_snapshot_create();
        assert!(exact_snapshot_apply(h,(&r as *const Revision).cast()));
        let offsets=b"{}";
        let read=|out:*mut u8,n| exact_snapshot_observe(h,offsets.as_ptr(),offsets.len(),out,n);
        let required=read(ptr::null_mut(),0);
        assert!(required>1);
        let mut bytes=vec![0x55;required+1];
        assert_eq!(read(bytes.as_mut_ptr(),required-1),required);
        assert!(bytes.iter().all(|&b| b==0x55));
        assert_eq!(read(bytes.as_mut_ptr(),required),required);
        assert_eq!(bytes[required],0x55);
        let value:serde_json::Value=serde_json::from_slice(&bytes[..required]).unwrap();
        let selected:Vec<_>=value["accessibility"].as_array().unwrap().iter()
            .map(|item|item["node"].as_u64().unwrap() as u32).collect();
        let mut wide=vec![0x55;required+1];
        assert_eq!(read(wide.as_mut_ptr(),wide.len()),required);
        assert_eq!(bytes,wide);
        println!("{}",json!(["ax",order,roles,Role::None as u32,selected,required,
            bytes[..required].iter().fold(0u64,|v,b|v.wrapping_mul(257).wrapping_add(*b as u64))]));
        exact_snapshot_free(h);
    }
}
fn main(){
    for i in 0..=100 {
        for (role,info) in [(false,Kind::of(i).map(|k|(k.name(),k.presented(Host::Uikit),k.presented(Host::Appkit)))),
                            (true,Role::of(i).map(|r|(r.name(),r.presented(Host::Uikit),r.presented(Host::Appkit))))] {
            println!("{}",json!(["admission",role,i,info]));
        }
    }
    harvested();
    geometry();
    points(false);
    points(true);
    retained();
    covered();
    for mode in 0..3 { accessibility(mode); }
}
