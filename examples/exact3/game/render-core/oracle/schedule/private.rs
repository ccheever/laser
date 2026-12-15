// Load private items from their original files at the pin. Their public
// dependencies come from the stock crate. The two carriers expose exactly
// the fields used by the original Pass::step and ScheduledPass::step.
#![allow(dead_code)]
use exact_game_render_core::{LINEAR_FORMAT, ORTHOGRAPHIC_DEPTH, TARGET_FORMAT};
use std::panic::catch_unwind;
include!("modules.rs");
include!("depth.rs");
mod gpu {pub use exact_game_render_core::MAX_READS;}
mod producer {
    pub use exact_game_render_core::Role;
    pub struct Pass<'a> {
        pub pass: &'a super::schedule::ScheduledPass,
    }
}
pub struct PipelineId(u32);
mod refusal {
    pub fn view_empty(w: u32, h: u32) -> ! {
        std::panic::panic_any((258u32, w, h))
    }
}
use schedule::{PassCamera, PassTarget};

fn words(label: &str, fields: &[u32]) {
    print!("{label}");
    for n in fields {
        print!(" {n}");
    }
    println!();
}

fn reason(err: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = err.downcast_ref::<&str>() {
        return s.to_string();
    }
    err.downcast_ref::<String>().unwrap().clone()
}

fn tile(extent: [u32; 2], rect: [u32; 4]) {
    let valid = catch_unwind(|| schedule::validate_tile_rect("a", extent, rect)).is_ok();
    words(
        "tile",
        &[
            extent[0],
            extent[1],
            rect[0],
            rect[1],
            rect[2],
            rect[3],
            valid as u32,
        ],
    );
}

fn screen(w: u32, h: u32, scale: u32) {
    let mut data = vec![w, h, scale];
    match catch_unwind(|| schedule::screen_matrix([w, h], f32::from_bits(scale))) {
        Ok(m) => {
            data.push(0);
            data.extend(m.map(f32::to_bits));
        }
        Err(e) => {
            assert_eq!(e.downcast_ref(), Some(&(258u32, w, h)));
            data.push(258);
            data.extend([u32::MAX; 16]);
        }
    }
    words("screen", &data);
}

fn target(tag: u32) -> PassTarget {
    match tag {
        0 => PassTarget::View,
        1 => PassTarget::Depth("shadow", SHADOW_SIZE),
        2 => PassTarget::Color("scene", SCENE_SIZE),
        3 => PassTarget::Linear("scene", SCENE_SIZE),
        _ => unreachable!(),
    }
}

fn fields(t: PassTarget) -> [u32; 4] {
    match t {
        PassTarget::View => [0; 4],
        PassTarget::Depth("shadow", [w, h]) => [1, 3, w, h],
        PassTarget::Color("scene", [w, h]) => [2, 4, w, h],
        PassTarget::Linear("scene", [w, h]) => [3, 4, w, h],
        _ => unreachable!(),
    }
}

fn chain(mask: u32, id: u32, ordinal: u32, target_id: u32) {
    let mut p = schedule::SCHEDULE[0];
    let t = target(target_id);
    let d = target((target_id + 1) % 4);
    let rect = [id, 33, 7, 8];
    if mask & 1 != 0 {
        p = p.named("linear");
    }
    if mask & 2 != 0 {
        p = p.camera(JITTERED_MATRIX);
    }
    if mask & 4 != 0 {
        p = p.screen();
    }
    p = p.target(t);
    if mask & 8 != 0 {
        p = p.color_only();
    }
    if mask & 16 != 0 {
        p = p.depth_from(d);
    }
    if mask & 32 != 0 {
        p = p.encoded_only();
    }
    if mask & 64 != 0 {
        p = p.tile(rect);
    }
    if mask & 128 != 0 {
        p = p.clear_only();
    }
    if mask & 256 != 0 {
        p = p.effect(ordinal);
    }
    let mut status = 0;
    if mask & 512 != 0 {
        match catch_unwind(|| p.step(PipelineId(id))) {
            Ok(stepped) => p = stepped,
            Err(e) => {
                status = match reason(e).as_str() {
                    "select an effect before its step" => 1,
                    "a step pipeline fits its tag" => 2,
                    s => panic!("{s}"),
                }
            }
        }
    }
    if mask & 1024 != 0 {
        p = p.effect(17);
    }
    if mask & 2048 != 0 {
        p = schedule::ScheduledPass::depth_only().named("shadow").target(t);
        if mask & 64 != 0 {
            p = p.clear(None, mask & 4096 != 0).camera(JITTERED_MATRIX).tile(rect);
        } else {
            p = p.camera(JITTERED_MATRIX);
        }
    }
    let (cam, matrix) = match p.camera {
        PassCamera::View => (0, 0),
        PassCamera::Matrix(m) => {
            assert_eq!(m, JITTERED_MATRIX);
            (1, 43)
        }
        PassCamera::Screen => (2, 0),
    };
    let resolved = p.camera.resolve(&SHADOW_MATRIX, &[0.; 16]);
    let index = if *resolved == JITTERED_MATRIX {
        43
    } else if *resolved == SHADOW_MATRIX {
        41
    } else {
        assert_eq!(*resolved, [0.; 16]);
        42
    };
    let extent = p.target.extent([80, 40]);
    let fmt = p.target.color_format(TARGET_FORMAT);
    let format = if fmt == LINEAR_FORMAT {
        6
    } else {
        assert_eq!(fmt, TARGET_FORMAT);
        0
    };
    let mut values = vec![mask, id, ordinal];
    values.extend(fields(t));
    values.extend(fields(d));
    values.extend([status, index, extent[0], extent[1], format]);
    let step = producer::Pass { pass: &p }.step().map(|v| v.0);
    let effect = p.effect_ordinal();
    let pipeline = step.map(|s| s + 2).unwrap_or(effect.is_some() as u32);
    let name = match p.name {
        "color" => 1,
        "linear" => 5,
        "shadow" => 3,
        _ => unreachable!(),
    };
    values.extend([name, p.role as u32, cam, matrix]);
    values.extend(fields(p.target));
    values.push(p.clear_color.is_some() as u32);
    values.extend(p.clear_color.unwrap_or_default().map(f32::to_bits));
    values.extend([
        p.clear_depth as u32,
        p.color_only as u32,
        0,
        p.reads.len() as u32,
        pipeline,
        effect.unwrap_or(0),
        p.depth_from.is_some() as u32,
    ]);
    values.extend(p.depth_from.map(fields).unwrap_or_default());
    values.extend([p.encoded_only as u32, p.tile.is_some() as u32]);
    values.extend(p.tile.unwrap_or_default());
    values.push(p.clear_only as u32);
    words("chain", &values);
}

#[cfg(projection_bench)]
include!("geometry_bench.rs");

#[cfg(fit_bench)]
include!("fit_bench.rs");

#[cfg(not(any(projection_bench,fit_bench)))]
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    declarations();
    fits();
    let max = u32::MAX;
    for size in [1, 2, 32, 64, 4096, max] {
        for (x, w) in [
            (0, 0),
            (0, size),
            (size - 1, 1),
            (size, 1),
            (max, 2),
            (1, max),
        ] {
            tile([size, size], [x, 0, w, 1]);
            tile([size, size], [0, x, 1, w]);
        }
    }
    let mut seed = 11037u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    for _ in 0..64 {
        tile([next(), next()], [next(), next(), next(), next()]);
    }
    for (w, h) in [(0, 1), (1, 0), (1, 1), (80, 40), (64, 64), (max, 16777217)] {
        for scale in [
            0, 0x80000000, 1, 0x00800000, 0x3f800000, 0x40200000, 0x7f7fffff, 0x7f800000,
            0x7fc00001, 0xbf800000,
        ] {
            screen(w, h, scale);
        }
    }
    for _ in 0..24 {
        screen(next(), next(), next());
    }
    for tag in 0..4 {
        for mask in [0, 3, 7, 255, 256, 512, 768, 2047] {
            chain(mask, 0, max, tag);
        }
    }
    for id in [1, max - 2, max - 1, max] {
        chain(768, id, 42, 1);
        chain(512, id, 42, 2);
    }
    for _ in 0..24 {
        chain(next() & 2047, next(), next(), next() % 4);
    }
    for mask in [2048, 2048 + 64, 2048 + 64 + 4096] {
        for x in [0, 1, 25, max] {
            chain(mask, x, 0, 1);
        }
    }
}
