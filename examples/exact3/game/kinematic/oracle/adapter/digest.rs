#[path = "../tests/common/script.rs"]
#[allow(dead_code)]
mod script;
use exact_game_core::{Identity,Sim};
use laser_k as k;
fn observe()->(u64,u64) {
    let begin=k::kin_script(0,0,0).unwrap();
    assert_eq!(begin.request,1);
    let mut sim=Sim::new::<script::Crowd>((),begin.argument,Identity::default()).unwrap();
    let step=k::kin_script(begin.request,0,0).unwrap();
    assert_eq!(step.request,2);
    sim.step(step.argument);
    let value=sim.world().resource::<script::Digest>().0;
    (value,sim.hash())
}
