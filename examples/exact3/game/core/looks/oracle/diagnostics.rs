pub fn record_errors() {
    let mut sim=Sim::new::<Hud>((),1,Identity::default()).unwrap();
    sim.present(&Settings::default());
    let l=sim.looks();
    println!("{}",read(l,Publication::<[f32;5]>::named("position")).unwrap_err());
    println!("{}",read(l,Publication::<[u32;4]>::named("position")).unwrap_err());
    an_absent_publication_needs_no_shape_or_decoder();
}
fn main(){record_errors();}
