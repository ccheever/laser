mod k {
    include!(env!("PORT_ABI"));
}
use exact_game_math::Vec3 as V;
use exact_game_physics_3d::{ConvexHull3D, StepError};
pub const PRISM_SIDES: u32 = 24;
const MAX_FACES: u32 = 64;
pub trait AddedHulls: Sized {
    fn prism(radius: f32, half_height: f32) -> Result<Self, StepError>;
    fn from_points(points: Vec<V>) -> Result<Self, StepError>;
}
fn error(code: u32, n: usize) -> StepError {
    match code{
 1=>StepError::Invalid("invalid prism dimensions. Supply a positive finite radius and half-height"),
 2=>StepError::Capacity{field:"point hull points",required:u64::try_from(n).unwrap(),limit:64},
 3=>StepError::Invalid("nonfinite hull point. Supply finite coordinates"),
 4=>StepError::Invalid("too few distinct hull points. Supply four distinct points spanning a volume"),
 5=>StepError::Capacity{field:"point hull faces",required:65,limit:64},
 6=>StepError::Invalid("degenerate point hull. Supply a resolved three-dimensional volume"),
 8=>StepError::Invalid("prism faces collapse or overflow. Rescale the radius and half-height to resolved local lengths"),
 _=>panic!("invalid K buffer contract {code}")
 }
}
fn seal(code: u32, n: usize, b: &[u32], prism: bool) -> Result<ConvexHull3D, StepError> {
    if code != 0 {
        return Err(error(code, n));
    }
    let vertices = b[2..194]
        .chunks_exact(3)
        .take(b[0] as usize)
        .map(|p| {
            V::new(
                f32::from_bits(p[0]),
                f32::from_bits(p[1]),
                f32::from_bits(p[2]),
            )
        })
        .collect();
    let faces = b[194..]
        .chunks_exact(65)
        .take(b[1] as usize)
        .map(|r| r[1..1 + r[0] as usize].to_vec())
        .collect();
    let result = ConvexHull3D::seal(vertices, faces);
    let status = k::hu_sealed(prism, result.is_ok()).unwrap();
    if status != 0 {
        return Err(error(status, n));
    }
    result
}
#[derive(Default, Debug)]
struct Work {
    triples: u64,
    sides: u64,
    masks: u64,
    turns: u64,
}
fn build(input: Vec<V>, work: &mut Work) -> Result<ConvexHull3D, StepError> {
    let mut data = [0; 4354];
    let mut w = [work.triples, work.sides, work.masks, work.turns];
    let src: Vec<u32> = input
        .iter()
        .take(65)
        .flat_map(|v| [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()])
        .collect();
    let code = k::hu_build(&src, &mut data, &mut w).unwrap();
    [work.triples, work.sides, work.masks, work.turns] = w;
    seal(code, input.len(), &data, false)
}
impl AddedHulls for ConvexHull3D {
    fn prism(r: f32, h: f32) -> Result<Self, StepError> {
        let mut data = [0; 4354];
        seal(k::hu_prism(r, h, &mut data).unwrap(), 0, &data, true)
    }
    fn from_points(p: Vec<V>) -> Result<Self, StepError> {
        build(p, &mut Work::default())
    }
}
