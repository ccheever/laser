#[test]
fn harvest_facts() {
    let (_, mut engine, _) = boot();
    for x in [-0.0,0.0,-1.,1.,0.5,f64::MAX,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1),4503599627370496.0] {
        let v = engine.set_place("en","en","UTC",x);
        println!("FACT place {} {}",x.to_bits(),v as u32);
        for y in [-1080.0,-1080.001,0.,1080.,1080.001,f64::NAN,f64::INFINITY] {
            let v = engine.set_time(x,y);
            println!("FACT time {} {} {}",x.to_bits(),y.to_bits(),v as u32);
        }
    }
}
