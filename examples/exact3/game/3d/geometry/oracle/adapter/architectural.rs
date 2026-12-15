use crate::shapes::{publish, Shape};
use exact_game_core::math::Vec3;
use g3_native as k;

fn piece(kind: u32, half: Vec3, bevel: f32, n: u32) -> Shape {
    let [x, y, z, w] = [half.x, half.y, half.z, bevel].map(f32::to_bits);
    let plan = k::g3_shape_arch_plan(kind, x, y, z, w, n).unwrap();
    match plan.status {
        0 => (),
        1 => {
            let what = [
                "a beveled cuboid's extents",
                "a wedge's half extents",
                "a gable roof's dimensions",
                "an arch's dimensions",
            ][kind as usize];
            panic!("{what}: one is not positive and finite; give positive, finite sizes");
        }
        2 => {
            assert_with_values!(
                false,
                "bevel must be smaller than every half extent",
                "bevel {bevel} must be smaller than every half extent {half:?}"
            );
        }
        3 => panic!("a gable roof's overhang must be finite and non-negative"),
        4 => panic!("an arch must have between 4 and 128 segments"),
        5 => {
            let height = half.y;
            let r_in = half.x * 0.5;
            assert_with_values!(
                false,
                "an arch's height must be at least half its span",
                "an arch's height ({height}) must be at least half its span ({r_in})"
            );
        }
        _ => unreachable!(),
    }
    let mut v = vec![0; plan.completed as usize * 7];
    let mut ix = vec![0; plan.remaining as usize];
    let mesh = match kind {
        0 => k::g3_shape_beveled_cuboid(x, y, z, w, &mut v, &mut ix),
        1 => k::g3_shape_wedge(x, y, z, &mut v, &mut ix),
        2 => k::g3_shape_gable_roof(x, y, z, w, &mut v, &mut ix),
        3 => k::g3_shape_arch(x, y, z, w, n, &mut v, &mut ix),
        _ => unreachable!(),
    }
    .unwrap();
    assert_eq!(
        (u64::from(mesh.vertex_count), u64::from(mesh.index_count)),
        (plan.completed, plan.remaining)
    );
    publish(&v, ix, mesh)
}
fn profile(lathe: bool, param: u32, source: &[[f32; 2]]) -> Shape {
    let points = source
        .iter()
        .flatten()
        .map(|v| v.to_bits())
        .collect::<Vec<_>>();
    let plan = k::g3_shape_profile_plan(lathe, param, &points).unwrap();
    match plan.status{
        0=>(),
        1=>panic!("an extruded polygon's half height: one is not positive and finite; give positive, finite sizes"),
        2=>panic!("extrude_polygon needs at least three finite 2D points"),
        3=>panic!("extrude_polygon needs non-zero area"),
        4=>panic!("a lathe must have between 3 and 128 segments"),
        5=>panic!("lathe needs at least two finite (radius >= 0, y) profile points"),
        6=>panic!("lathe profile produced no triangles"),
        7=>panic!("mesh exceeds addressable vertex or index storage"),
        _=>unreachable!(),
    }
    let mut v = vec![0; plan.completed as usize * 7];
    let mut ix = vec![0; plan.remaining as usize];
    let mesh = if lathe {
        k::g3_shape_lathe(&points, param, &mut v, &mut ix)
    } else {
        let mut order = vec![0; source.len()];
        k::g3_shape_extrude_polygon(&points, param, &mut order, &mut v, &mut ix)
    }
    .unwrap();
    publish(&v, ix, mesh)
}
impl Shape {
    pub fn beveled_cuboid(half: Vec3, bevel: f32) -> Shape {
        piece(0, half, bevel, 0)
    }
    pub fn wedge(half: Vec3) -> Shape {
        piece(1, half, 0., 0)
    }
    pub fn gable_roof(half_width: f32, height: f32, half_length: f32, overhang: f32) -> Shape {
        piece(2, Vec3::new(half_width, height, half_length), overhang, 0)
    }
    pub fn arch(span: f32, height: f32, thickness: f32, depth: f32, segments: u32) -> Shape {
        piece(3, Vec3::new(span, height, thickness), depth, segments)
    }
    pub fn extrude_polygon(points: &[[f32; 2]], half_height: f32) -> Shape {
        profile(false, half_height.to_bits(), points)
    }
    pub fn lathe(points: &[[f32; 2]], segments: u32) -> Shape {
        profile(true, segments, points)
    }
}
