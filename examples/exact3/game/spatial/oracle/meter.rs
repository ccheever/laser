use exact_game_core::*;
use exact_game_spatial::{self as spatial, Grid, Filter};
use exact_game_core::math::Vec3;
struct Two;
impl Grid for Two {const CELL:f32=2.;const COARSE:u32=8;}
struct Bare;
impl Game for Bare {
    type Args=();
    fn registration()->Registration {meter::register::<Two>(Registration::new())}
    fn setup(_: &mut World,_:&()){}
    fn tick(_: &mut World,_:&Input,_:&()){}
}
mod meter {
    include!("body.rs");
    pub fn record(w:&mut World)->Vec<u8>{
        let m=w.capability_mut::<Meter>();
        let mut v=m.name().as_bytes().to_vec();
        let cp=m.checkpoint();
        v.push(cp.is::<()>() as u8);
        m.restore(cp.as_ref());
        let mut writer=data::Writer::new();
        m.save(&mut writer);
        let bytes=writer.into_bytes();
        v.push(u8::try_from(bytes.len()).unwrap());
        let mut reader=data::Reader::new(&bytes);
        v.push((m.load(&mut reader).is_ok() && reader.finish().is_ok()) as u8);
        let Cost::Bytes(n)=m.checkpoint_cost() else{panic!()};
        v.extend(n.to_le_bytes());
        v.push(m.as_any().is::<Meter>() as u8);
        v.push(m.as_any_mut().is::<Meter>() as u8);
        spatial::of(w).within(Vec3::ZERO,1.,Filter::ALL);
        let _=work(w);
        reset_work(w);
        assert_eq!(work(w).cells,0);
        v
    }
}
fn main(){
    let mut sim=Sim::new::<Bare>((),1,Identity::default()).unwrap();
    let v=sim.edit(meter::record);
    std::fs::write(std::env::args().nth(1).unwrap(),v).unwrap();
}
