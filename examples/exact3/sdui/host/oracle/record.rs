use exact_sdui_host::*;
use exact_sdui_wire::NodeKind;
fn main() {
    if std::env::args().nth(1).as_deref()==Some("domains") { domains(); return; }
    fixtures();
    leaf();
    chart();
    scenes();
    state();
    let mut kinds = Vec::new();
    for frame in [scene_projection::build_hand_encoded_x3wd_mortgage(), hardening_1222::build_chart_and_event_widget(5001)] {
        let mut host = WidgetHost::new(7001);
        let mut region = WidgetRegion::new(exact_core::sub_arena::SubArenaId(1), 11, 0xBEEF, "Fallback");
        let step=region.mount_skeleton_frame(&mut host,&frame,exact_core::sub_arena::SubArenaQuota::SANDBOXED_DEFAULT).unwrap();
        kinds.extend(step.projected.nodes.iter().map(|n|n.kind));
    }
    kinds.extend((0..=255).filter_map(NodeKind::from_tag));
    println!("pub fn test_sh_role() -> bool:");
    for k in kinds {
        println!("\tif sh_role({})!={}: return false", k as u8, role_for_kind(k).unwrap());
    }
    println!("\treturn sh_role(18)==0 and sh_role(127)==0 and sh_role(130)==0");
}
