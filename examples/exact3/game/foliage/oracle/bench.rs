use exact_game_3d::{Atmosphere, CloudShadow, Environment, Fill, SceneLighting, Sun};
use exact_game_core::math::Vec3;
use exact_game_foliage::FoliageField;
fn main() {
    let l = SceneLighting {
        sun: Sun::new(Vec3::new(0., -1., 0.), 80000.),
        fill: Fill::new(Vec3::new(0., -1., 0.), 0.),
        environment: Environment::day(),
        atmosphere: Atmosphere::default(),
        cloud_shadow: CloudShadow::default(),
    };
    let mut f = FoliageField::from_lighting(&l, Default::default());
    let start = std::time::Instant::now();
    let mut count = 0;
    for n in 1..=160000 {
        f.blade_count = n;
        count += u32::from(std::hint::black_box(&f).validate().is_ok());
    }
    println!("{} {}", start.elapsed().as_nanos(), count);
}
