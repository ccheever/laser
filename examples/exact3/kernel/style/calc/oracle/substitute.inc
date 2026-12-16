use super::super::{Dimension, Env};
pub(super) fn substitute(text: &str, env: &Env) -> Option<String> {
    let source = super::bridge::input(text)?;
    let ctx = [
        env.cols as u32,
        env.rows as u32,
        super::bridge::segment_count(env).try_into().ok()?,
        u32::from(env.titlebar_area.is_some()),
    ];
    let mut dst = vec![0; (text.len() + 8).min(u32::MAX as usize)];
    let mut frames = vec![0; 96];
    loop {
        let v = laser_style::ks_calc_substitute(
            source,
            super::env::linked(),
            &ctx,
            &mut frames,
            &mut dst,
        )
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

pub(super) fn value(mut d: Dimension, env: &Env, basis: Option<f64>) -> Option<f64> {
    use super::{bridge, Entry};
    let ctx = bridge::context(env, basis);
    loop {
        let mut v = laser_style::KsDimension::default();
        let mut words: &[u64] = &[];
        let mut flags = 16;
        match &d {
            Dimension::Auto => {}
            Dimension::Intrinsic(_) => v.tag = 1,
            Dimension::Points(x) => {
                v.tag = 2;
                v.aBits = x.to_bits();
            }
            Dimension::Percent(x) => {
                v.tag = 3;
                v.aBits = x.to_bits();
            }
            Dimension::Calc(p, x) => {
                v.tag = 4;
                v.aBits = p.to_bits();
                v.bBits = x.to_bits();
            }
            Dimension::Env(e, x) => {
                v.tag = 5;
                v.edge = *e as u32;
                v.aBits = x.to_bits();
            }
            Dimension::Region(r, e, x) => {
                v.tag = 6;
                v.kind = *r as u32;
                v.edge = *e as u32;
                v.aBits = x.to_bits();
            }
            Dimension::Segment(kind, x, y, a) => {
                v.tag = 7;
                v.kind = *kind as u32;
                v.x = (*x).into();
                v.y = (*y).into();
                v.aBits = a.to_bits();
            }
            Dimension::Viewport(u, x) => {
                v.tag = 8;
                v.kind = *u as u32;
                v.aBits = x.to_bits();
            }
            Dimension::Compare(c) => {
                v.tag = 9;
                if let Entry::Tree(t) = &c.0.value {
                    v.comparison = 1;
                    words = t.words();
                    flags = t.flags;
                }
            }
        }
        let mut stack = vec![0; 1 + words.len() / 2];
        let status = laser_style::ks_calc_sub_dimension(
            &v,
            words,
            &ctx,
            &bridge::fields(env, flags, true),
            &mut vec![0; words.len()],
            &mut stack,
        )
        .unwrap();
        d = match (status, d) {
            (0, _) => return None,
            (1, _) => return Some(f64::from_bits(stack[0])),
            (2, Dimension::Compare(c)) => c.substituted(env)?,
            (3, Dimension::Compare(c)) => c.localized(env)?,
            _ => unreachable!(),
        };
    }
}
