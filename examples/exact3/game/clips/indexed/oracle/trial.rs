use exact_game_asset::animation::AnimatedModel;
use exact_game_clips_indexed::{sample_nodes, InPlay};
use exact_game_math::Pose;

pub fn trial() -> [u32; 3] {
    let (bytes, _) = crate::fixture::make(2, 1);
    let model = AnimatedModel::read(&bytes).unwrap();
    let clip = model.clip(0).unwrap();
    let entry = InPlay::paired(clip, clip.id, clip.length, 0, 1.0).unwrap();
    let mut output = [Pose::IDENTITY; 2];
    sample_nodes(model, &[entry], 0, &mut output).unwrap();
    let t = output[0].translation;
    [t.x, t.y, t.z].map(f32::to_bits)
}
