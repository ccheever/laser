use super::*;
use exact_game_3d::{Atmosphere,CloudShadow,Environment,Fill,Sun};
use exact_game_core::math::Vec3;
use std::fmt::Write;
#[test]
fn harvest(){
    let lighting=SceneLighting{
        sun:Sun::new(Vec3::new(0.,-1.,0.),80000.).shadows(false),
        fill:Fill::new(Vec3::new(0.,-1.,0.),0.),
        environment:Environment::day(), atmosphere:Atmosphere::default(), cloud_shadow:CloudShadow::default()
    };
    let mut f=FoliageField::from_lighting(&lighting,RoadProfile::default());
    let mut v=String::new();
    for n in [0,1,1000,10000,40000,100000,160000,160001,u32::MAX]{
        f.blade_count=n;
        writeln!(v,"pub fn test_fl_count{n}() -> bool:\n\treturn fl_count({n})=={}",f.validate().is_ok()).unwrap();
    }
    std::fs::write(std::env::var("VECTORS").unwrap(),v).unwrap();
}
