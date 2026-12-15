use crate::{abi::ffi, driver::*, pack::*};
use exact_game_core::{
    data::refusal::{raise_refusal, Argument, Refusal},
    Lens,
};

#[cfg(test)]
fn frame_lens(l: Lens) -> ! {
    let mut a = [0; 50];
    a[..5].copy_from_slice(&lens(l));
    raise(374, &[0; 200], &a)
}
pub fn raise(status: u32, s: &Words, a: &Args) -> ! {
    let mut fields = [0; 7];
    assert_eq!(
        ffi::cam_refusal(status, s[0], a[49], a, s, &mut fields).unwrap(),
        0
    );
    deliver(fields, a)
}
pub fn deliver(fields: [u32; 7], a: &Args) -> ! {
    let [code, tag, x, y, z, w, _] = fields;
    let what = match tag {
        101 => "view size",
        102 => "safe insets",
        103 | 104 => "safe rect",
        105 => "look_rotation",
        106 => "follow rotation",
        206 => "frame rotation",
        107 => "bounds",
        108 => "follow offset",
        208 => "orbit pivot_offset",
        109 => "follow half_life",
        209 => "orbit aim_half_life",
        309 => "frame half_life",
        110 => "look_ahead",
        111 => "orbit distance",
        112 => "pitch_limits",
        113 => "orbit distance half-life",
        114 => "frame min",
        115 => "frame max",
        116 => "shake max_translation",
        216 => "shake max_rotation",
        117 => "shake frequency",
        120 => "aim angles",
        121 => "Clearance::clear",
        122 => "the camera framing these points (frame points nearer the origin)",
        _ => "",
    };
    let value = f(x);
    let choice = u64::from(x) | (u64::from(y) << 32);
    let len = z;
    macro_rules! emit{
        ($id:literal,$msg:literal $(,$arg:expr)*)=>{
            if cfg!(any(exact_delivery_refusals,exact_camera_delivery_refusals,all(target_arch="wasm32",not(debug_assertions)))){
                raise_refusal(Refusal{code:$id,arguments:vec![$($arg.into()),*]})
            }else{panic!($msg)}
        }
    }
    match code {
        10 => {
            let (lo, hi) = (f(x), f(y));
            panic!("min > max, or either was NaN. min = {lo:?}, max = {hi:?}")
        }
        150..=154 => {
            let name = ["height", "fov_y", "near", "shift.x", "shift.y"][(code - 150) as usize];
            let repair = [
                "a finite height > 0",
                "a finite fov_y in (0, pi)",
                "a finite near > 0",
                "a finite shift.x offset",
                "a finite shift.y offset",
            ][(code - 150) as usize];
            panic!("lens {name}={value}: use {repair}")
        }
        360 => emit!("E0360", "{what} must be finite", what),
        361 => emit!("E0361", "{what} must be >= 0", what),
        362 => emit!("E0362", "{what} must be > 0, got {value}", what, value),
        363 => emit!("E0363", "{what} must be non-zero", what),
        364 => emit!("E0364", "direction must be non-zero"),
        365 => emit!("E0365", "direction is parallel to up"),
        366 => emit!("E0366", "invalid bounds"),
        367 => emit!(
            "E0367",
            "bounds require camera rotation in the XY plane (roll about Z only)"
        ),
        368 => emit!("E0368", "dead zone fractions must be in 0.0..=1.0"),
        369 => emit!("E0369", "bounds require orthographic lens"),
        370 => emit!("E0370", "director requires at least one rig"),
        371 => emit!(
            "E0371",
            "director choice {choice} out of range ({len})",
            choice,
            len
        ),
        372 => emit!("E0372", "margin must be in 0.0..0.5"),
        373 => emit!("E0373", "frame limits must satisfy min <= max"),
        374 => {
            let (id, vals) = match tag {
                430 => ("E0430", vec![x, y, z]),
                431 => ("E0431", vec![x, y, z, w]),
                _ => unreachable!(),
            };
            let nested = Argument::Nested(Box::new(Refusal {
                code: id,
                arguments: vals.into_iter().map(Argument::Float).collect(),
            }));
            let original = if a[0] == 0 {
                Lens::orthographic(f(a[1]))
            } else {
                Lens::perspective(f(a[1]), f(a[2]))
            };
            let original = original.with_shift(exact_game_math::Vec2::new(f(a[3]), f(a[4])));
            emit!("E0374", "unsupported lens: {original:?}", nested)
        }
        375 => emit!("E0375", "invalid pitch limits"),
        376 => emit!("E0376", "recover must be >= shorten"),
        377 => emit!("E0377", "shake frequency must be <= 65536"),
        _ => panic!("invalid camera protocol {code}"),
    }
}
