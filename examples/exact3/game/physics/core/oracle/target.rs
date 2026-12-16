// Compile the unmodified physics implementation for the destination itself.
use exact_game_math::Vec3;
use exact_game_physics_core::{math, query::request::Request, Query};

#[no_mangle]
pub extern "C" fn bias(
    raw: f32,
    cap: f32,
    held: f32,
    mass: f32,
    decay: f32,
    speed: f32,
    rest: f32,
    swept: bool,
) -> u32 {
    math::contact_bias(raw, cap, held, mass, decay, speed, (rest, swept)).to_bits()
}

#[no_mangle]
pub extern "C" fn bounds(
    kind: u32,
    x: f32,
    y: f32,
    z: f32,
    bx: f32,
    by: f32,
    bz: f32,
    d: f32,
    planar: bool,
    i: usize,
) -> u32 {
    let a = Vec3::new(x, y, z);
    let b = Vec3::new(bx, by, bz);
    let query = match kind {
        0 => Query::Ray {
            origin: a,
            direction: b,
            max_distance: d,
        },
        2 => Query::OverlapPoint(a),
        4 => Query::OverlapRegion { min: a, max: b },
        5 => Query::Nearest {
            point: a,
            max_distance: d,
        },
        _ => unreachable!(),
    };
    let r = Request::new(query, planar, |_, _| unreachable!())
        .unwrap()
        .bounds;
    [r.min.x, r.min.y, r.min.z, r.max.x, r.max.y, r.max.z][i].to_bits()
}
