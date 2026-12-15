pub fn record(){
    let mut sim=Sim::new::<Hud>((),1,Identity::default()).unwrap();
    let floats=Publication::<[f32;4]>::named("switch");
    let integers=Publication::<[u32;4]>::named("switch");
    fn emit<T:Data>(looks:&Looks,key:Publication<T>,id:u32){
        let name=key.shape().0;
        let (status,value)=match read(looks,key) {
            Ok(Some(v))=>(1,Some(data::encode(&v))),
            Ok(None)=>(0,None),
            Err(error)=>{
                assert!(error.contains(name) && error.contains("fix:"));
                (2,None)
            }
        };
        println!("D {name} {id} {status} {}",value.map_or("-".to_owned(),|v| v.iter().map(|b|format!("{b:02x}")).collect()));
    }
    for i in 0..2 {
        if i!=0 {sim.step(1);}
        sim.present(&Settings::default());
        let looks=sim.looks();
        println!("A {}",looks.serial());
        for change in looks.publication_changes(looks.serial()-1){
            let v=change.value().unwrap();
            let id=if v.name()=="switch" && i==1 {2} else {1};
            let bytes=v.bytes().iter().map(|b|format!("{b:02x}")).collect::<String>();
            println!("V {} {id} {bytes} {}",v.name(),v.born());
        }
        let hash=sim.hash();
        emit(looks,POSITION,1);
        emit(looks,Publication::<u8>::named("absent"),0);
        emit(looks,Publication::<[f32;5]>::named("position"),3);
        emit(looks,Publication::<[u32;4]>::named("position"),2);
        emit(looks,floats,1);
        emit(looks,integers,2);
        assert_eq!(sim.hash(),hash);
    }
    let a=publish(Publication::<f32>::named("score"),&0.);
    for n in [0u32,1] {
        let b=publish(Publication::<u32>::named("score"),&n);
        println!("E {n} {}",u32::from(a==b));
    }
    println!("J {a:?}");
}
