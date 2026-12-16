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

#[test]
fn harvest_callback_before_open() {
    let (plan, _, _) = boot();
    let mut engine:CoreEngine=CoreEngine::new(&plan, 1, HostInputs{
        viewport:DEFAULT_VIEWPORT,platform:Box::new(Fixed),column:StyleColumn::Web
    }).unwrap();
    let captured=String::from("moved into host facts");
    let mut calls=0;
    assert_eq!(engine.update_host_facts(|f|{
        calls+=1;
        f.activities_json=Some(captured);
        f.seed=-0.;
    }),Verdict::Accepted);
    assert_eq!(engine.update_host_facts(|f|{
        calls+=1;
        assert_eq!(f.activities_json.as_deref(),Some("moved into host facts"));
        assert_eq!(f.seed.to_bits(),(-0.0f64).to_bits());
    }),Verdict::Accepted);
    assert_eq!(calls,2);
}
