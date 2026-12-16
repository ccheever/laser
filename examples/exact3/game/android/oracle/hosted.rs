use exact_game_android::*;
use exact_game_core::PointerPhase;
use exact_game_host::{HostTime, Refusal};
use exact_game_hosted::DeviceEvent;
use exact_game_input::GamepadAxis;
use exact_game_mount::Posted;
use exact_game_session::Pad;
use std::io::Write;
pub fn answers() {
    let mut dst = std::fs::File::create("hosted.bin").unwrap();
    let games = ["drift", "greybox"].map(|name| Registered {
        name,
        hosted: |_, _| unreachable!(),
        bundle_sha256: None,
        hosted_with_assets: None,
    });
    let mut seed = 101;
    for i in 0..96 {
        let name = [
            None,
            Some("drift"),
            Some("greybox"),
            Some("garden"),
            Some(""),
            Some("drif"),
        ][i % 6];
        let choice = match chosen(&games, name) {
            Ok(g) => {
                if g.name == "drift" {
                    1
                } else {
                    2
                }
            }
            Err(Refusal(e)) => {
                assert!(e.contains("greybox"));
                0
            }
        };
        let id = [-1, 0, 1, i32::MIN, i32::MAX][i % 5];
        let at = HostTime(9);
        let axis = GamepadAxis::ALL[i % 6];
        let value = f32::from_bits(super::random(&mut seed));
        let Posted::Device {
            event: DeviceEvent::Pad(device, Pad::Axis(_, out)),
            ..
        } = posted(AndroidEvent::PadAxis {
            at,
            device: id,
            axis,
            value,
        })
        else {
            panic!()
        };
        let Posted::Device {
            event: DeviceEvent::Pad(left, Pad::Left),
            ..
        } = posted(AndroidEvent::PadRemoved { at, device: id })
        else {
            panic!()
        };
        let points = [[0., 0.], [12.5, 7.25], [540., 1170.5]][i % 3];
        let Posted::Device {
            event: DeviceEvent::Pointer(p),
            ..
        } = posted(AndroidEvent::Pointer {
            at,
            points,
            phase: PointerPhase::Down,
        })
        else {
            panic!()
        };
        let safe = [21., 63., 0., 42.].map(|v| v / 2.625);
        let facts = host_facts(exact_android_shell::ViewFacts {
            pixels: [1080, 2340],
            density: 2.625,
            points,
            safe_area: safe,
        });
        dst.write_all(&[choice, axis as u8]).unwrap();
        for n in [
            id as u32,
            device,
            left,
            value.to_bits(),
            out.to_bits(),
            points[0].to_bits(),
            points[1].to_bits(),
        ]
        .into_iter()
        .chain(safe.map(f32::to_bits))
        .chain(facts.safe.map(f32::to_bits))
        {
            dst.write_all(&n.to_le_bytes()).unwrap();
        }
        for f in [p.at[0], p.at[1], p.origin[0], p.ratio] {
            dst.write_all(&f.to_le_bytes()).unwrap();
        }
    }
}
