// Supplementary callers for public bindings the upstream tests may not use.
// Run the identical program over the untouched crate and the K overlay.
use exact_sdui_host::{*,ffi::*,scene_project::*};
use exact_sdui_wire::{NodeKind,NodeAttr,NodeAction,NumFmt,SeriesPoint,StylePresetTable,WireNode};
fn main(){
    let ast=vec![1,1,0,b'x'];
    let math=WireNode{parent:u16::MAX,kind:NodeKind::Math,template_id:0,style_rule:0,
        attrs:vec![NodeAttr::MathAst(ast.clone())],action:NodeAction::None};
    let island=WireNode{kind:NodeKind::ComponentIsland,attrs:vec![NodeAttr::IslandRef{
        component_id:"c".into(),slot_name:"s".into(),fallback_node:Some(1)}],..math.clone()};
    let nodes=build_remote_nodes(&[island,math.clone()],&["c".into()].into(),&Default::default(),&StylePresetTable::new());
    println!("remote {:?} {}",nodes.iter().map(|n|n.node_idx).collect::<Vec<_>>(),prj1_max_nodes_for_profile("first_party"));
    println!("leaf {:?}",lower_node_leaf_scene(&math,18.).unwrap());
    println!("math {:?}",lower_math_leaf(&ast,18.,true).unwrap());
    let d=lower_diagram_leaf(&[0;6],None).unwrap();
    println!("diagram {d:?} {:?}",encode_sdv1(&decode_sdv1(&d).unwrap()).unwrap());
    println!("chart {:?} {:?}",scrub_nearest(&[],0.),lower_chart(ChartMark::Bar,1,"x",&[],NumFmt::Plain,100.,100.).err());
    let points=[SeriesPoint{x:1.,y:3.},SeriesPoint{x:2.,y:4.}];
    let bars=lower_chart(ChartMark::from_u8(1).unwrap(),2,"a",&points,NumFmt::Plain,100.,100.).unwrap();
    println!("scrub {:?} {:?} {} {}",bars.scrub_lookup(0.),ChartMark::from_u8(6),
        encode_hit_targets_wire(&bars.hit_targets),encode_base64(&bars.wire));
    // Compare the audited inputs through both public call paths.
    for (mark,fmt,xy) in [
        (ChartMark::Line,NumFmt::Plain,[(0.,1.),(-0.,2.)]),
        (ChartMark::Bar,NumFmt::Fixed2,[(1.,0.),(2.,-0.)]),
    ] {
        let pts=xy.map(|(x,y)|SeriesPoint{x,y});
        let c=lower_chart(mark,3,"s",&pts,fmt,300.,150.).unwrap();
        println!("domain {mark:?} {:?}",[c.x_min,c.x_max,c.y_min,c.y_max].map(f32::to_bits));
        let error=lower_chart(mark,3,&"s".repeat(65519),&pts,fmt,300.,150.).unwrap_err();
        println!("label {error}");
    }
    let mut targets=bars.hit_targets.clone();
    targets[1].x=f32::NAN;
    println!("nan neighbor {:?}",scrub_nearest(&targets,targets[0].x).map(|t|t.point_idx));
    let mut sc=ProjectedScene{profile:"sandboxed",revision:1,nodes,..Default::default()};
    sc.nodes[0].action=ProjectedAction::Local{assignment_count:65536,emit_action:None};
    println!("assignment {:?}",sc.to_prj1_bytes(None,0).unwrap());
    for (previous,current) in [(0.,-0.),(f64::NAN,f64::NAN)] {
        sc.nodes[0].number_value=Some(previous);
        let mut next=sc.clone();
        next.revision=2;
        next.nodes[0].number_value=Some(current);
        println!("delta {:?} {:?}",next.to_prj1_bytes(Some(&sc),1).unwrap(),next.to_json_bytes());
    }
    for tag in 0..=u8::MAX {
        if let Some(kind)=NodeKind::from_tag(tag) {
            println!("kind {tag} {} {:?}",semantic_tag(kind),role_for_kind(kind));
        }
    }
    sc.revision=8;
    let mut text=sc.nodes[0].clone();
    text.kind=NodeKind::Text;
    text.semantic_tag=semantic_tag(text.kind);
    text.text="x".into();
    sc.nodes=vec![text;512];
    for (i,v) in sc.nodes.iter_mut().enumerate(){ v.node_idx=i as _; }
    for (n,index) in [(512,300),(2,0)] {
        sc.nodes.truncate(n);
        let mut prev=sc.clone();
        prev.revision=6;
        prev.nodes[index].kind=NodeKind::Kpi;
        prev.nodes[index].semantic_tag=semantic_tag(NodeKind::Kpi);
        println!("kind change {:?}",sc.to_prj1_bytes(Some(&prev),6).unwrap());
    }
    let mut prev=sc.clone();
    prev.revision=6;
    prev.nodes[1].text="y".into();
    for since in [0,5,6,7,8] {
        println!("revision {since} {:?}",sc.to_prj1_bytes(Some(&prev),since).unwrap());
    }
    let h=exact_sdui_host_create(277,18,700.);
    assert!(!h.is_null());
    unsafe {
        let status=exact_sdui_copy_arena_leaf_scene(h,0,0,18.,std::ptr::null_mut(),0,&mut 0);
        exact_sdui_host_destroy(h);
        assert_eq!(status,SDUI_ERR_INVALID_ARG);
        println!("empty {status}");
    }
}
