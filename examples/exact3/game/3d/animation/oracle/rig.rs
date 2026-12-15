use exact_game_asset::animation::OwnedAnimatedModel;
use exact_game_asset::Refused;
struct Model {
    handle: u64,
    weights: u32,
    nodes: Vec<u32>,
    record: Option<OwnedAnimatedModel>,
}
struct Host {
    models: Vec<Model>,
    draw_stride: u32,
    weights: Vec<u8>,
}
include!("rig_body.rs");
pub fn sample(out: &mut Vec<u8>, b: Vec<u8>, old: u32) {
    let owner = OwnedAnimatedModel::read(b).unwrap();
    let m = owner.view();
    let mut h = Host {
        models: vec![Model {
            handle: 9,
            weights: 2,
            nodes: vec![],
            record: None,
        }],
        draw_stride: old,
        weights: vec![0xab; 104],
    };
    h.bind(m).unwrap();
    out.extend((owner.bytes().len() as u32).to_le_bytes());
    out.extend(owner.bytes());
    out.extend(old.to_le_bytes());
    out.extend((h.models[0].nodes.len() as u32).to_le_bytes());
    for &n in &h.models[0].nodes {
        out.extend(n.to_le_bytes());
    }
    out.extend(&h.weights);
    h.models[0].record = Some(owner);
    let mut dst = [0x5a; 88];
    h.material(9, 0, &mut dst);
    out.extend(dst);
}
