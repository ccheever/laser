#![allow(dead_code)]
include!("pubshape_def.rs");

fn bytes(value: &[u8]) {
    eprintln!("{}", value.len());
    for x in value { eprintln!("{x}"); }
}
fn digest(data: &[u8]) -> u64 {
    data.iter().fold(0u64, |h,b| h.wrapping_mul(257).wrapping_add(u64::from(*b)))
}
fn show(value: &Publish) {
    for word in [digest(value.name().as_bytes()), value.born(), value.bytes().len() as u64,
                 digest(value.bytes())] { println!("{word}"); }
    match value.refusal() {
        Some(error) => {
            for word in [1u64,digest(error.0.as_bytes()),error.1.into(),error.2.into(),error.3.into()] {
                println!("{word}");
            }
        },
        None => for _ in 0..5 { println!("0"); },
    }
}
fn capture(value: &Publish, declaration: u32) -> Publish {
    eprintln!("{declaration}");
    bytes(value.bytes());
    match value.refusal() {
        Some(error) => {
            bytes(error.0.as_bytes());
            eprintln!("{}\n{}\n{}",error.1,error.2,error.3);
        },
        None => eprintln!("0\n0\n0\n0"),
    }
    show(value);
    value.clone()
}
fn main() {
    let mut sim=Sim::new::<Hud>((),1,Identity::default()).unwrap();
    let mut kept = Vec::new();
    for frame in 0..2 {
        if frame!=0 { sim.step(1); }
        sim.present(&Settings::default());
        let looks=sim.looks();
        kept.push(capture(looks.publication("position").unwrap(),0));
        kept.push(capture(looks.publication("switch").unwrap(),frame+1));
    }
    drop(sim);
    kept.push(capture(&Publish::new(Publication::named("late"),&u64::MAX),3));
    kept.push(capture(&Publish::new(Publication::named("items"),&vec![7u8;257]),4));
    let proof=kept.clone();
    drop(kept);
    for value in proof.iter().rev() { show(value); }
}
