use exact_game_asset::{
    animation::{AnimatedModel, AnimationClip},
    Refused,
};
use exact_game_math::Pose;
mod k {
    include!(env!("PORT_ABI"));
}
#[derive(Clone, Copy, Debug)]
pub struct InPlay<'a> {
    pub clip: AnimationClip<'a>,
    pub position: u64,
    pub weight: f32,
}

fn status(code: u32) -> Result<(), Refused> {
    match code {
        0 => Ok(()),
        1 => Err(Refused::Unlike),
        2 => Err(Refused::Field),
        3 => Err(Refused::Index),
        _ => unreachable!(),
    }
}
impl<'a> InPlay<'a> {
    pub fn paired(
        clip: AnimationClip<'a>,
        id: u64,
        length: u32,
        position: u64,
        weight: f32,
    ) -> Result<Self, Refused> {
        status(k::gci_pair(clip.id, clip.length, id, length, weight).unwrap())?;
        Ok(Self {
            clip,
            position,
            weight,
        })
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    #[cfg(debug_assertions)]
    pub nodes: u64,
    #[cfg(debug_assertions)]
    pub curves: u64,
    #[cfg(debug_assertions)]
    pub keys: u64,
}
pub fn sample_nodes(
    model: AnimatedModel<'_>,
    entries: &[InPlay<'_>],
    first: u32,
    output: &mut [Pose],
) -> Result<Work, Refused> {
    sample(model, entries, first, output, false)
}
pub fn sample_joints(
    model: AnimatedModel<'_>,
    entries: &[InPlay<'_>],
    first: u32,
    output: &mut [Pose],
) -> Result<Work, Refused> {
    sample(model, entries, first, output, true)
}
fn sample(
    model: AnimatedModel<'_>,
    entries: &[InPlay<'_>],
    first: u32,
    output: &mut [Pose],
    palette: bool,
) -> Result<Work, Refused> {
    let mut inputs = [(&[][..], &[][..]); 3];
    let mut meta = [0; 9];
    for (i, e) in entries.iter().take(3).enumerate() {
        inputs[i] = e.clip.k_slices();
        meta[3 * i] = e.position;
        meta[3 * i + 1] = e.clip.length.into();
        meta[3 * i + 2] = e.weight.to_bits().into();
    }
    let (nodes, joints) = model.k_slices();
    let [(a, b), (c, d), (e, f)] = inputs;
    let mut work = [0; 3];
    const _: () = assert!(std::mem::size_of::<Pose>() == 40 && std::mem::align_of::<Pose>() == 4);
    // SAFETY: Pose, Vec3 and Quat are repr(C), ten contiguous f32 fields.
    // All bit patterns are valid. The exclusive loan ends before returning.
    let count = output
        .len()
        .checked_mul(10)
        .filter(|&n| u32::try_from(n).is_ok())
        .ok_or(Refused::Index)?;
    let words = unsafe { std::slice::from_raw_parts_mut(output.as_mut_ptr().cast::<u32>(), count) };
    status(
        k::gci_sample(
            nodes,
            joints,
            a,
            b,
            c,
            d,
            e,
            f,
            &meta,
            entries.len().try_into().unwrap_or(u32::MAX),
            first,
            palette,
            words,
            &mut work,
        )
        .map_err(|_| Refused::Index)?,
    )?;
    Ok(Work {
        #[cfg(debug_assertions)]
        nodes: work[0],
        #[cfg(debug_assertions)]
        curves: work[1],
        #[cfg(debug_assertions)]
        keys: work[2],
    })
}
