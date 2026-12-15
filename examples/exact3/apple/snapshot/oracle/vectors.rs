use exact_apple_session::*;
use exact_scene::{Revision, Producer, Tables, Item, Node, Kind, Role, Host};
use serde_json::json;
use std::ffi::c_void;
include!("projection.inc");
include!("snapshot_cases.inc");
extern "C" {
    fn exact_snapshot_observe(raw:*const c_void,p:*const u8,n:usize,out:*mut u8,cap:usize)->usize;
}
fn sample(turns:&[Revision],ids:&[u32]) {
    unsafe {
        let h=exact_snapshot_create();
        for (step,r) in turns.iter().enumerate() {
            let (wire,rects,roles,removed)=columns(r);
            let ok=exact_snapshot_apply(h,(r as *const Revision).cast());
            let mut n=0;
            let error=exact_snapshot_error(h,&mut n);
            let reason=String::from_utf8_lossy(std::slice::from_raw_parts(error,n));
            let all=exact_snapshot_all(h,&mut n);
            let all=std::slice::from_raw_parts(all,n);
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
            println!("{}",json!(["turn",step,wire,rects,roles,removed,ok,reason,all,observations,exact_snapshot_has_modal(h)]));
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
fn points(){
    let mut t=Tables{roots:vec![9],..Default::default()};
    let flags=exact_scene::flag::SCROLLS;
    for (id,x,y,children) in [(9,0.5,-3.0,vec![0]),(0,-8.,1.5,vec![1]),(1,12.,32.,vec![])] {
        let node=Node{node:id,generation:1,x,y,width:32.5,height:16.,flags,..Default::default()};
        t.items.push(Item{node,children});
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
        println!("{}",json!(["points",wire,rects,[[9u32,(-1.5f32).to_bits(),2.25f32.to_bits()],[0,4f32.to_bits(),6f32.to_bits()]],points,length]));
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
    points();
}
