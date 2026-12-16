use super::{window_hooks::*, SwiftHooks, windows_columns as col, windows_views as views};
use super::super::motion;
use serde_json::{json,Value};
use std::path::PathBuf;

fn paths(files: Vec<PathBuf>) -> String {
    files.iter().map(|p| format!("{}\n",p.strip_prefix(crate::root()).unwrap().display())).collect()
}

fn record_owner(rows:&mut Vec<Value>, h:&SwiftHooks) {
    let mut out=String::new();
    emit_owner_hooks(&mut out,h);
    let (words,text)=col::words(&h.route_detents);
    rows.push(json!(["at_emit_owner_hooks",[col::hooks(h),col::owner(h.owner),h.appearance,words,text],out]));
}

fn session(rows:&mut Vec<Value>,mask:u32,splits:&[(u32,u32,u32,u32)],specs:&[(u32,Vec<String>)]) {
    let f=|i:u32| mask&(1u32<<i)!=0;
    let mut out=String::new();
    emit_session_hooks(&mut out,f(0),f(1),f(2),f(3),f(4),splits,specs);
    let (words,text)=col::words(specs);
    let split:Vec<_>=splits.iter().flat_map(|&(a,b,c,d)|[a,b,c,d]).collect();
    rows.push(json!(["at_emit_session_hooks",[f(0),f(1),f(2),f(3),f(4),split,words,text],out]));
}

fn plan_cases(rows:&mut Vec<Value>,src:&str) {
    let plan=contract::compile(src).unwrap_or_else(|e| panic!("{src}: {e:?}"));
    let p=&plan;
    let v=views::project(p);
    let sites=views::sites(p);
    let owner=owner_policy(p);
    rows.push(json!(["at_owner_policy",[p.router.is_some(),!p.route_inspectors.is_empty(),sites,v.nodes,
        v.bindings,v.events,v.derives,col::codes(p),p.code,v.spans,v.text],col::owner(owner)]));
    let specs=route_detent_specs(p);
    let (ends,raw)=col::raw(p);
    let mut spans=vec![];
    for (id,words) in &specs {
        spans.extend([*id,words.len() as u32]);
        let mut cursor=if *id==1 {0} else {ends[*id as usize-2] as usize};
        for w in words {
            cursor+=raw[cursor..].windows(w.len()).position(|s|s==w.as_bytes()).unwrap();
            spans.extend([cursor as u32,w.len() as u32]);
            cursor+=w.len();
        }
    }
    rows.push(json!(["at_route_detent_specs",[ends,raw],spans]));
    let splits=route_split_specs(p);
    let expected:Vec<_>=splits.iter().flat_map(|&(a,b,c,d)|[a,b,c,d]).collect();
    rows.push(json!(["at_route_split_specs",[col::split_rows(p)],expected]));
    if !specs.is_empty() {session(rows,1,&splits,&specs);}
    if src.contains("reorderFor") {
        for (gestures,snap,reveal) in [(true,false,false),(false,true,false),(false,false,true)] {
            record_owner(rows,&SwiftHooks{owner:OwnerPolicy{element_scroll:reveal,..owner},gestures,snap,scroll:true,viewport:true,..Default::default()});
        }
    }
    for (canvas,resident,dynamic) in [(false,false,false),(false,true,false),(false,false,true),(true,false,false),(true,true,true)] {
        let transform=crate::selection::uses_box_transforms(p);
        let mut files=vec![];
        let (a,b,c)=attach_effect_hosts(p,canvas,resident,dynamic,transform,&mut files);
        let flags=(a as u8)|((b as u8)<<1)|((c as u8)<<2);
        let selected:Vec<_>=p.nodes.iter().enumerate().map(|(i,_)|exact_core_plan::selectable_text::<{u32::MAX}>(p,exact_plan::NodesId(i as u32)) as u8).collect();
        rows.push(json!(["at_attach_effect_hosts",[canvas,resident,dynamic,transform,exact_core_plan::uses_text_selection(p),
            selected,exact_core_plan::uses_selection_group(p),exact_core_link::plan_uses_gradient(p),exact_core_link::plan_uses_box_shadow(p),
            exact_core_link::plan_uses_scroll_edge(p)],format!("{}{}",flags as char,paths(files))]));
        let mut files=vec![];
        let result=match motion::select(p,canvas,resident,dynamic,&mut files) {
            Ok(on)=>format!("{}{}",on as u8 as char,paths(files)), Err(e)=>format!("\x02{e}")
        };
        rows.push(json!(["at_motion_select",[canvas,resident,dynamic,exact_core_link::plan_uses_press_feedback(p),exact_core_link::plan_uses_animations(p)],result]));
    }
}

#[test]
fn windows_reference() {
    let mut rows=Vec::new();
    for mask in 0..16u32 {
        let f=|i:u32|mask&(1u32<<i)!=0;
        let (a,b,c,d)=(f(0),f(1),f(2),f(3));
        if mask<8 {
            let mut out=String::new();
            motion::emit_effect_hooks(&mut out,&SwiftHooks{scroll_edge:a,refresh:b,motion:c,..Default::default()});
            rows.push(json!(["at_emit_effect_hooks",[a,b,c],out]));
            let mut files=vec![];
            attach_navigation_hosts(a,b,c,&crate::root(),&mut files);
            rows.push(json!(["at_attach_navigation_hosts",[a,b,c],paths(files)]));
            for fail in 0..=3 {
                let dir=tempfile::tempdir().unwrap();
                let names=["ExglWire.swift","ShadowWire.swift","MotionWire.swift"];
                if fail!=0 { std::fs::create_dir(dir.path().join(names[fail-1])).unwrap(); }
                let mut files=vec![];
                let result=motion::emit_wire_sources(dir.path(),a,b,c,&mut files);
                let mut published=Vec::new();
                for file in files {
                    let i=names.iter().position(|n|file.ends_with(n)).unwrap();
                    assert_eq!(std::fs::read(&file).unwrap(),[exact_scene::EXGL_SWIFT,exact_scene::SHADOW_SWIFT,exact_scene::MOTION_SWIFT][i].as_bytes());
                    published.push(i+1);
                }
                rows.push(json!(["wire",[mask,fail],[published,result.is_err()]]));
            }
        }
        if mask<4 {
            let mut out=String::new();
            emit_app_hooks(&mut out,a,b);
            rows.push(json!(["at_emit_app_hooks",[a,b],out]));
            let mut h=SwiftHooks{appearance:b,pinned_headers:a,..Default::default()};
            let mut files=vec![];
            h.select_chrome_badges(a,&mut files);
            assert_eq!(h.chrome_badges,!files.is_empty());
            rows.push(json!(["at_select_chrome_badges",[a,b],paths(files)]));
            for name in ["","SceneScroll","λ\nBase"] {
                let mut out=String::new();
                h.emit_scroll_base(&mut out,name);
                rows.push(json!(["at_emit_scroll_base",[b,a,name],out]));
            }
        }
        for app in ["notes","apple-tabs","other","notes!","apple-tabr"] {
            let mut files=vec![];
            attach_development_sources(a,b,c,d,app,&crate::root(),&mut files);
            rows.push(json!(["at_attach_development_sources",[a,b,c,d,app],paths(files)]));
        }
        let mut out=String::new();
        SwiftHooks{fold_env:a,field:b,native_views:c,keyboard_geometry:d,..Default::default()}.emit_viewport_hooks(&mut out);
        rows.push(json!(["at_emit_viewport_hooks",[a,b,c,d],out]));
        let mut files=vec![];
        let mut out=String::new();
        select_menus(&mut out,&mut files,a,b,c,d);
        rows.push(json!(["at_select_menus",[a,b,c,d,true],paths(files)]));
        rows.push(json!(["at_select_menus",[a,b,c,d,false],out]));
    }
    for name in ["ExglWire.swift","ShadowWire.swift","MotionWire.swift"].iter().enumerate() {
        rows.push(json!(["at_motion_wire_name",[name.0+1],name.1]));
    }
    let specs=vec![(9,vec!["bogus".into()]),(4294967295,["medium","invalid","100%","fit-content","large","1e70","5e-324%","5e-324","1.7976931348623157e308","0%","-1","100.01%","NaN","inf","0.000003%","1.25"].map(String::from).to_vec()),(2,vec!["fit-content".into(),"fit-content".into()])];
    for mask in 0..32 {
        session(&mut rows,mask,&[(3,0,1,3),(1,u32::MAX,333,991)],&specs);
    }
    session(&mut rows,17,&[],&[]);
    session(&mut rows,1,&[],&specs[..1]);
    let mut seed=0x71234567u32;
    for i in 0..42 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mask=match i {0=>0,1=>u32::MAX,_=>seed};
        let f=|j:u32|mask&(1u32<<j)!=0;
        let owner=OwnerPolicy{enabled:f(14),keep_height:f(15),owner_keyboard:f(16),regions:f(17),inspector:f(18),
            search_detail:f(19),inset_padding:f(20),dynamic_inset_padding:f(21),scroll_credit:f(22),reorder_credit:f(23),
            element_scroll:f(24),scroll_indicators:f(25),scroll_completion:f(26),routed:f(27)};
        record_owner(&mut rows,&SwiftHooks{chrome_badges:f(0),resident:f(1),development:f(2),scroll:f(3),hrefs:f(4),
            drag_links:f(5),local_drops:f(6),spring_links:f(7),header_search:f(8),window_host:f(9),snap:f(10),
            gestures:f(11),viewport:f(12),modal_sheets:f(13),appearance:f(28),owner,
            route_detents:if f(29){specs.clone()}else{vec![]},..Default::default()});
    }
    for source in include!("windows_cases.in") { plan_cases(&mut rows,source); }
    std::fs::write(std::env::var("WINDOWS_ROWS").unwrap(),serde_json::to_vec(&rows).unwrap()).unwrap();
}
