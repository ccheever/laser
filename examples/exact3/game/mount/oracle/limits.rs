// Exercise public refusal priority and text with no simulated world.
use exact_game_host::{HostTime, ViewFacts, WallTime};
use exact_game_mount::{channel, Forecast, FrameExecutor, FrameHost, Posted, WindowId};
use exact_gpu_device::{Capabilities, Recorder};
fn main() {
    let (mut h, n) = channel::<(), u32>();
    let wall = WallTime(23);
    let view = ViewFacts {
        points: [1., 1.],
        scale: 1.,
        safe: [0.; 4],
    };
    let mut bad = view;
    bad.points[0] = f32::NAN;
    let event = || Posted::Device {
        at: HostTime(1),
        event: (),
    };
    println!("{:?}", h.input(event()));
    println!("{:?}", h.end_window(WindowId(0), wall).err());
    println!("{:?}", h.end_window(WindowId(2), wall).err());
    for size in [0.0, 0.49, 0.5, 8192.0, 8192.5, f32::INFINITY, f32::NAN] {
        let mut f = view;
        f.points[0] = size;
        println!("size {:?}", h.size(WindowId(1), f));
    }
    for inset in [-1., -0., 0., f32::INFINITY, f32::NAN] {
        let mut f = view;
        f.safe[3] = inset;
        println!("inset {:?}", h.size(WindowId(1), f));
    }
    for id in 2..=128 {
        h.window(WindowId(id), 17, view, wall).unwrap();
    }
    for (id, f) in [
        (128, bad),
        (129, bad),
        (128, view),
        (129, view),
        (130, view),
        (u64::MAX, view),
    ] {
        println!("offer {id} {:?}", h.window(WindowId(id), 19, f, wall));
    }
    let mut count = 0;
    while h.stop(wall).is_ok() {
        count += 1;
    }
    println!(
        "reserved {count} {:?} {:?}",
        h.start(wall),
        h.focus(HostTime(1), wall, false)
    );
    println!("{:?} {:?}", h.unmount(wall, true), h.unmount(wall, false));
    println!(
        "{:?} {:?}",
        h.input(event()),
        h.window(WindowId(130), 22, bad, wall)
    );
    drop(n);
    println!(
        "{:?} {:?}",
        h.size(WindowId(2), bad),
        h.window(WindowId(129), 23, view, wall)
    );

    let mut f = Forecast::with_clock(
        1.try_into().unwrap(),
        WallTime(u64::MAX - 1),
        || 2,
        |_| unreachable!(),
    );
    f.cap(3.try_into().unwrap());
    let mut d = Recorder::new(42, Capabilities(0));
    println!(
        "{:?} {:?} {:?} {:?}",
        f.wall_time(),
        f.target_kind(),
        f.format(),
        f.register(&mut d, &[1])
    );
    println!(
        "{:?} {:?} {:?}",
        f.fits(&mut d, [1, 1]),
        f.poll_by(&d),
        f.expires(&d, exact_gpu_device::SubmissionId(1), 9)
    );
    println!("{:?} {:?}", f.attach(&mut d, &(), [1, 1]), f.detach(&mut d));
    f.updates(true).unwrap();
    f.visible(&mut d, false).unwrap();
    f.envelope(b"payload", None).unwrap();
    f.output(exact_game_mount::Output::FreshPresses);
    let ended = f.end_generation(&mut d);
    let retained = f.close_retained_generation();
    let _next = f.recover(Some(d), 43).unwrap();
    println!("forecast {:?} {} {}", f.saved, ended.len(), retained.len());
}
