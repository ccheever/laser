use crate::producer::{models::Mode, Solids, SolidsFault};
use crate::{bridge, Shadows};
use exact_game_core::{math::Vec3, Camera, Lens, ViewId};
use exact_game_render_core::{Filter, Fitted, FrameAt, Pipeline, PipelineId, Registrar, Sampled};
use g3_native as k;
include!("sun_static.rs");
pub(crate) static NAMES: [&str; 3] = SHADOW_PASSES;

pub fn shadow_receiver_wgsl(cascades: u32) -> String {
    let write = |buf: &mut [u8]| {
        k::g3_shadow_receiver_wgsl(cascades, cfg!(exact_baked_shaders), buf).unwrap()
    };
    let n = write(&mut []);
    assert!(
        n != u32::MAX,
        "shadow_receiver_wgsl supports 0..=3 cascades, got {cascades}"
    );
    let mut dst = vec![0; n as usize];
    assert_eq!(write(&mut dst), n);
    String::from_utf8(dst).unwrap()
}

pub(crate) struct Parts<M: Mode> {
    #[cfg(not(exact_baked_shaders))]
    pub text: fn(&mut String, &Shadows),
    pub declare: fn(&Solids<M>, &mut Registrar<'_>, (&Shadows, Filter), &mut Vec<PipelineId>),
    pub read: fn(Pipeline, &Shadows) -> Pipeline,
    pub fit: fn(&mut Solids<M>, &FrameAt, &mut Fitted<'_>),
    pub forget: fn(&mut Solids<M>, ViewId),
}
// The producer implements its rigid and animated entry points separately.
macro_rules! parts {
    ($mode:ty, $high:literal) => {
        Parts {
            #[cfg(not(exact_baked_shaders))]
            text: text::<$high>,
            read: read_cascades,
            fit: Solids::<$mode>::fit_cascades,
            forget: Solids::<$mode>::forget_fit,
            declare: |solids, r, (s, filter), pipelines| {
                let mut cmds = [0; 30];
                let n = k::g3_sun_plan(
                    &bridge::shadows(*s),
                    solids.local_shadows.is_some(),
                    solids.fault(SolidsFault::CastersUnbiased),
                    &mut cmds,
                )
                .unwrap();
                assert!(n > 0);
                for cmd in cmds[..n as usize].chunks_exact(3) {
                    let (a, b) = (cmd[1], cmd[2]);
                    match cmd[0] {
                        1 => r.depth_passes(&NAMES[..a as usize], [b; 2]),
                        2 => r.comparison_sampler(a, filter),
                        3 => pipelines.push(r.pipeline(read_cascades(
                            solids.colour(a as usize, ENTRIES[b as usize]),
                            s,
                        ))),
                        4 => {
                            let p = solids.depth(a as usize);
                            pipelines.push(r.pipeline(if b == 0 {
                                p
                            } else {
                                p.depth_bias(BIAS.0, f32::from_bits(b))
                            }));
                        }
                        _ => panic!("invalid sun command"),
                    }
                }
            },
        }
    };
}
pub(crate) static PARTS: Parts<()> = parts!((), false);
pub(crate) static PARTS_HIGH: Parts<()> = parts!((), true);
impl<M: crate::producer::models::Moving> Parts<M> {
    pub(crate) const VALUE: Self = parts!(M, false);
    pub(crate) const VALUE_HIGH: Self = parts!(M, true);
}
fn read_cascades(mut pipeline: Pipeline, s: &Shadows) -> Pipeline {
    let mut indices = [0; 3];
    let n = k::g3_sun_reads(s.cascades, &mut indices).unwrap();
    for &i in &indices[..n as usize] {
        pipeline = pipeline.samples(i, NAMES[i as usize], Sampled::Depth);
    }
    pipeline
}
#[cfg(not(exact_baked_shaders))]
fn text<const HIGH: bool>(out: &mut String, s: &Shadows) {
    let write = |dst: &mut [u8]| k::g3_sun_text(s.cascades, HIGH, dst).unwrap();
    let n = write(&mut []);
    assert_ne!(n, u32::MAX);
    let mut buf = vec![0; n as usize];
    assert_eq!(write(&mut buf), n);
    out.push_str(std::str::from_utf8(&buf).unwrap());
}
pub(crate) fn camera(c: &Camera, aspect: f32, toward: Vec3) -> [u32; 16] {
    let t = c.pose.translation;
    let q = c.pose.rotation;
    let shift = c.lens.shift();
    let (kind, h, near) = match c.lens {
        Lens::Perspective { fov_y, near, .. } => (1, fov_y, near),
        Lens::Orthographic { height, .. } => (2, height, 0.),
        _ => (0, 0., 0.),
    };
    let mut words = [0; 16];
    words[0] = kind;
    words[1..].copy_from_slice(
        &[
            h, near, shift.x, shift.y, aspect, t.x, t.y, t.z, q.x, q.y, q.z, q.w, toward.x,
            toward.y, toward.z,
        ]
        .map(f32::to_bits),
    );
    words
}

pub(crate) fn fit(
    c: &Camera,
    aspect: f32,
    toward: Vec3,
    s: &Shadows,
    flags: (bool, bool, bool),
) -> Option<[[f32; 16]; 3]> {
    fit_with_room(c, aspect, toward, s, flags, crate::cascade_room(s))
}
pub(crate) fn fit_with_room(
    c: &Camera,
    aspect: f32,
    toward: Vec3,
    s: &Shadows,
    (snap, reach, room): (bool, bool, bool),
    padding: f32,
) -> Option<[[f32; 16]; 3]> {
    let flags = (snap as u32) | ((reach as u32) << 1) | ((room as u32) << 2);
    let mut m = [0; 48];
    let cam = camera(c, aspect, toward);
    let ok =
        k::g3_cascade_fit(&cam, &bridge::shadows(*s), flags, padding.to_bits(), &mut m).unwrap();
    if let Some(path) = std::env::var_os("G3_FIT_TRACE") {
        use std::io::Write;
        let mut row = Vec::new();
        for w in cam
            .into_iter()
            .chain([
                s.cascades,
                s.size,
                s.distance.to_bits(),
                s.quality as u32,
                s.filter_radius.to_bits(),
                flags,
                padding.to_bits(),
                ok as u32,
            ])
            .chain(m)
        {
            row.extend(w.to_le_bytes());
        }
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        file.write_all(&row).unwrap();
    }
    ok.then(|| std::array::from_fn(|i| std::array::from_fn(|j| f32::from_bits(m[i * 16 + j]))))
}
pub(crate) fn splits(c: &Camera, s: &Shadows) -> [f32; 4] {
    let mut words = [0; 4];
    assert!(k::g3_splits(&camera(c, 0., Vec3::ZERO), &bridge::shadows(*s), &mut words).unwrap());
    words.map(f32::from_bits)
}
