use super::super::{Dimension, Env};
pub(super) fn substitute(text: &str, env: &Env) -> Option<String> {
    let ctx = [
        env.cols as u32,
        env.rows as u32,
        env.segments.len().try_into().unwrap(),
        u32::from(env.titlebar_area.is_some()),
    ];
    let mut dst = vec![0; text.len() + 8];
    let mut frames=vec![0; 96];
    loop {
        let v =
            laser_style::ks_calc_substitute(text.as_bytes(), super::env::linked(), &ctx, &mut frames, &mut dst)
                .unwrap();
        match v >> 32 {
            0 => return None,
            1 => {
                dst.truncate(v as u32 as usize);
                return Some(String::from_utf8(dst).unwrap());
            }
            2 => dst.resize(super::bridge::grow(dst.len()), 0),
            3 => frames.resize(super::bridge::grow(frames.len()), 0),
            _ => unreachable!(),
        }
    }
}
