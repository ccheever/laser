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
    let h=exact_sdui_host_create(277,18,700.);
    assert!(!h.is_null());
    unsafe {
        let status=exact_sdui_copy_arena_leaf_scene(h,0,0,18.,std::ptr::null_mut(),0,&mut 0);
        exact_sdui_host_destroy(h);
        assert_eq!(status,SDUI_ERR_INVALID_ARG);
        println!("empty {status}");
    }
}
