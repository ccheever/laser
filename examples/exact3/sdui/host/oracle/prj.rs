fn projected(sc:&ProjectedScene) {
    let full=sc.to_prj1_bytes(None,0).unwrap();
    println!("\tif not sh_recode(b: {},profile: {},want: {}): return false",literal(&full),literal(sc.profile.as_bytes()),literal(&full));
    let json=ProjectedScene::from_prj1_bytes(&full).unwrap().1.to_json_bytes();
    println!("\tif not sh_json_case(b: {},profile: {},want: {}): return false",literal(&full),literal(sc.profile.as_bytes()),literal(&json));
    let mut next=sc.clone();
    next.revision+=1;
    next.nodes[0].style+=1;
    let delta=next.to_prj1_bytes(Some(sc),sc.revision).unwrap();
    println!("\tif not sh_delta_case(b: {},profile: {},want: {}): return false",literal(&full),literal(sc.profile.as_bytes()),literal(&delta));
}
fn scenes() {
    let frame=scene_projection::build_hand_encoded_x3wd_mortgage();
    let mut host=WidgetHost::new(7001);
    let mut w=WidgetRegion::new(exact_core::sub_arena::SubArenaId(1),11,0xBEEF,"Fallback");
    w.mount_skeleton_frame(&mut host,&frame,exact_core::sub_arena::SubArenaQuota::SANDBOXED_DEFAULT).unwrap();
    let mut scene=w.projected.clone();
    println!("pub fn test_sh_projection() -> bool:");
    projected(&scene);
    scene.profile="first_party";
    let n=&mut scene.nodes[0];
    n.text="é\n😀".into();
    n.island=Some(("component".into(),"main".into()));
    n.placeholder=Some("hint".into());
    n.aria_label=Some("label".into());
    n.bool_value=Some(false);
    n.action=ProjectedAction::ServerAction{action_name:"send".into()};
    scene.nodes[1].action=ProjectedAction::Local{assignment_count:3,emit_action:Some("update".into())};
    projected(&scene);
    println!("\treturn true\npub fn test_sh_prj_errors() -> bool:\n\tvar rows: FixedArray[u64,128]=fixed_new()");
    let orig=scene.to_prj1_bytes(None,0).unwrap();
    for (j,x) in [(0,0),(4,2),(5,3),(6,3),(6,2),(23,1),(24,17),(33,127),(41,255),(44,255)] {
        let mut buf=orig.clone();
        buf[j]=x;
        let code=ProjectedScene::from_prj1_bytes(&buf).err().map_or(0,|e|e as u32+1);
        println!("\tif as_u32(sh_prj_decode(b: {},edit t: rows.as_mut_slice()))!={code}: return false",literal(&buf));
    }
    println!("\treturn sh_cuts({})",literal(&orig));
}
