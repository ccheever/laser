use exact_game_native_sound::ring::ring;
use std::fmt::Write;

#[test]
fn generated_ring(){
    let mut trace=String::new();
    let mut state=731u32;
    for cap in [0,1,2,3,7,16,63,128] {
        let (mut send,mut receive)=ring::<Box<u32>>(cap,None);
        for i in 0..1024 {
            state=state.wrapping_mul(1664525).wrapping_add(1013904223);
            if state>>30==0 || i%64<20 {
                let mut inside=None;
                let ret=send.send_during(Box::new(state),||inside=receive.recv());
                writeln!(trace,"{cap} {i} {state} during {inside:?} {ret:?}").unwrap();
            }else if state&4==0{
                writeln!(trace,"{cap} {i} {state} send {:?}",send.send(Box::new(state))).unwrap();
            }else{
                writeln!(trace,"{cap} {i} {state} receive {:?}",receive.recv()).unwrap();
            }
        }
    }
    std::fs::write(concat!(env!("PORT"),"/ring.trace"),trace).unwrap();
}
