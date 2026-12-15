use exact_game_host::{HostTime, Level, ViewFacts, WallTime};
use exact_game_mount::*;
use std::time::Duration;
fn main() {
    let (mut h, n) = channel::<(), ()>();
    let post = |h: &mut Handle<(), ()>| {
        h.input(Posted::Device {
            at: HostTime(0),
            event: (),
        })
        .unwrap_err()
        .kind
    };
    println!("before {:?}", post(&mut h));
    let t = WallTime(9);
    let end = h.end_window(WindowId(1), t).unwrap();
    for _ in 0..2 {
        println!("wait {:?}", end.wait(Duration::ZERO));
    }
    let f = ViewFacts {
        points: [64., 40.],
        scale: 2.,
        safe: [1., 2., 3., 4.],
    };
    for id in [0, 1, 3, 2, 2, 3] {
        println!(
            "offer {id} {:?}",
            h.window(WindowId(id), (), f, t).err().map(|e| e.kind)
        );
    }
    let mut count = 0;
    while h.pressure(Level::Nominal, Level::Fair).is_ok() {
        count += 1;
    }
    println!("full {count}");
    h.unmount(t, false).unwrap();
    println!("after {:?}", post(&mut h));
    drop(n);
    println!("done {:?}", end.wait(Duration::ZERO));
}
