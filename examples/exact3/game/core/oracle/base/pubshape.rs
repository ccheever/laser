include!("pubshape_def.rs");
fn send(bytes:&[u8]) {
    eprintln!("{}",bytes.len());
    for block in bytes.chunks(8) {
        let mut word=[0u8;8];
        word[..block.len()].copy_from_slice(block);
        eprintln!("{}",u64::from_le_bytes(word));
    }
}
fn declared<T: Data>(key: Publication<T>) {
    let (name,shape) = key.shape();
    let mut w=data::Writer::new();
    shape.encode(&mut w);
    send(name.as_bytes());
    send(w.as_bytes());
    println!("{}",w.as_bytes().len());
    for b in w.as_bytes() {println!("{b}");}
}
fn check<T: Data>(looks:&Looks,key:Publication<T>) {
    let code = match read(looks,key) {
        Ok(None)=>0,
        Ok(Some(_))=>1,
        Err(message)=>{
            assert!(message.contains("requested") && message.contains("Publication declaration"));
            2
        }
    };
    println!("{code}");
}
fn main() {
    let wrong = Publication::<[f32;5]>::named("position");
    let ints = Publication::<[u32;4]>::named("position");
    let floats = Publication::<[f32;4]>::named("switch");
    let change = Publication::<[u32;4]>::named("switch");
    let absent = Publication::<u8>::named("absent");
    let equal = Publication::<[f32;4]>::named("position");
    declared(floats); declared(POSITION); declared(wrong); declared(ints);
    declared(change); declared(absent); declared(equal);
    let mut sim=Sim::new::<Hud>((),1,Identity::default()).unwrap();
    for frame in 0..3 {
        if frame==2 {sim.step(1);}
        if frame!=0 {sim.present(&Settings::default());}
        let looks=sim.looks();
        check(looks,floats); check(looks,POSITION); check(looks,wrong); check(looks,ints);
        check(looks,change); check(looks,absent); check(looks,equal);
    }
}
