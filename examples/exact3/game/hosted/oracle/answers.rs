// Link the public reference crate. Use the contract game's constructor,
// frame clock and exact scale fixtures, plus deterministic boundary probes.
use exact_game_host::*;
use exact_game_hosted::{DeviceEvent, HostedWorld};
fn fresh() -> HostedWorld {
    exact_game_drift::hosted(Default::default()).unwrap()
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|x| format!("{x:02x}")).collect()
}
fn main() {
    let levels = [Level::Nominal, Level::Fair, Level::Serious, Level::Critical];
    let mut w = fresh();
    w.shaders(Format::Rgba8Unorm, 0, &mut |_| Ok(())).unwrap();
    w.view(ViewFacts {
        points: [400., 200.],
        scale: 2.,
        safe: [0.; 4],
    })
    .unwrap();
    let mut frame = Frame {
        commands: vec![],
        bytes: vec![],
    };
    for m in levels {
        for t in levels {
            w.pressure(m, t);
            let a = w
                .frame(
                    FrameClock {
                        began: HostTime(0),
                        target: HostTime(0),
                        period: 16_666_667,
                    },
                    &mut frame,
                )
                .unwrap();
            let [x, y] = w.internal_pixels().unwrap();
            println!(
                "pressure {} {} {} {} {x} {y}",
                m as u32,
                t as u32,
                w.render_scale() as u32,
                a.max_hz
            );
        }
    }
    let mut seed = 0x59ce79u64;
    let limit = 9007199254740992.0f64;
    let inputs = [
        0.,
        -0.,
        -1.5,
        limit,
        -limit,
        limit + 2.,
        -limit - 2.,
        limit * 2.,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ];
    for x in inputs.into_iter().chain((0..20).map(|_| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        f64::from_bits(seed)
    })) {
        for axis in 0..2 {
            let mut d = [0.; 2];
            d[axis] = x;
            let r = w.admit(Input::Device {
                at: HostTime(16_666_667),
                event: DeviceEvent::Motion(d),
            });
            println!("motion {} {} {}", d[0].to_bits(), d[1].to_bits(), r.is_ok());
        }
    }
    for s in [
        "".to_string(),
        "a".repeat(63),
        "a".repeat(64),
        "F".repeat(64),
        "G".repeat(64),
        format!("+{}", "0".repeat(63)),
        format!("{}+0", "0".repeat(62)),
        format!(" {}+0 ", "0".repeat(62)),
        "5".repeat(65),
        format!("\u{2003}{}\r\n", "A8".repeat(32)),
    ] {
        let code = match fresh().with_bundle_sha256_hex(&s) {
            Ok(_) => 0,
            Err(e) if e.0.starts_with("expected") => 1,
            _ => 2,
        };
        println!("hex {} {code}", hex(s.as_bytes()));
    }
    for (mark, now) in [
        (0, 0),
        (12, 8),
        (300, 700),
        (1, u64::MAX),
        (u64::MAX, u64::MAX),
    ] {
        let bytes = fresh().save(WallTime(mark)).unwrap();
        let Made::Ready { mut world, .. } = fresh().into_made(Some(&bytes), WallTime(now)).unwrap()
        else {
            panic!()
        };
        let resumed = world.save(WallTime(now)).unwrap();
        println!(
            "save {mark} {now} {} {}",
            hex(&bytes[..27]),
            hex(&resumed[..27])
        );
    }
    for n in [0, 1, 31, 32, 33, 64] {
        let mut w = fresh();
        for i in 0..n {
            w.push_haptic(WorldHaptic::new(i, 0.25, 0.75));
        }
        let cues = w.take_haptics();
        println!(
            "haptic {n} {} {}",
            cues.len(),
            cues.iter().map(|x| x.kind as u32).sum::<u32>()
        );
    }
    for n in [0, 1, 65535, 65536, 65537] {
        let mut w = fresh().with_record(move |_| Some("a".repeat(n)));
        let mut s = String::new();
        println!("custom {n} {}", w.record(&mut s).is_ok());
    }
}
