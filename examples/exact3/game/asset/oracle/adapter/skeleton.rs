pub use crate::k::Matrix;
pub fn compose(
    model: crate::animation::AnimatedModel<'_>,
    poses: &[exact_game_core::math::Pose],
    worlds: &mut [Matrix],
    palette: &mut [Matrix],
) -> Result<(), crate::Refused> {
    crate::result(crate::k::compose(
        model.sections[0],
        model.sections[1],
        poses,
        worlds,
        palette,
    ))
}
