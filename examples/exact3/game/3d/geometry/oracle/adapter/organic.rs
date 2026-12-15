use crate::shapes::publish;
use g3_native as k;

fn organic(kind: u32, radius: f32, height: f32, n: u32, seed: u32) -> Shape {
    let r = radius.to_bits();
    let h = height.to_bits();
    let plan = k::g3_shape_organic_plan(kind, r, h, n).unwrap();
    match plan.status{
        0=>(),
        1=>panic!("a grass tuft's blades must have between 2 and 32 segments"),
        2=>panic!("a grass tuft's dimensions: one is not positive and finite; give positive, finite sizes"),
        3=>panic!("a boulder's radius: every dimension must be finite and in (0, 10000]"),
        4=>panic!("a boulder's detail must have between 1 and 3 segments"),
        5=>panic!("a canopy's dimensions: every dimension must be finite and in (0, 10000]"),
        6=>panic!("a canopy's lobes must have between 3 and 8 segments"),
        _=>unreachable!(),
    }
    let mut v = vec![0; plan.completed as usize * 7];
    let mut ix = vec![0; plan.remaining as usize];
    let shape = match kind {
        0 => k::g3_shape_grass_tuft(n, r, h, &mut v, &mut ix),
        1 => k::g3_shape_boulder(r, n, seed, &mut v, &mut ix),
        2 => k::g3_shape_canopy(r, h, n, seed, &mut v, &mut ix),
        _ => unreachable!(),
    }
    .unwrap();
    assert_eq!(
        (u64::from(shape.vertex_count), u64::from(shape.index_count)),
        (plan.completed, plan.remaining)
    );
    publish(&v, ix, shape)
}
impl Shape {
    pub fn grass_tuft(blades: u32, radius: f32, height: f32) -> Shape {
        organic(0, radius, height, blades, 0)
    }
    pub fn boulder(radius: f32, detail: u32, seed: u32) -> Shape {
        organic(1, radius, 0., detail, seed)
    }
    pub fn canopy(radius: f32, height: f32, lobes: u32, seed: u32) -> Shape {
        organic(2, radius, height, lobes, seed)
    }
}
