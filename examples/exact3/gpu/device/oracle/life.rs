use exact_gpu_device::*;
include!(concat!(env!("S"), "/abi/device.rs"));

fn main() {
    let mut x = 4815u32;
    for gen in [0, 7, u32::MAX] {
        let mut l = Lifecycle::new(gen);
        let mut state = [0, 0, 0, 0, gen, 0];
        for i in 0..10000 {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            let e = (x >> 12) % 12;
            let size = Size {
                width: i % 77,
                height: i % 63,
            };
            let scale =
                Scalar([0, 0x80000000, 0x7f800000, 0x7fc00001, 1, x, 0x3f800000][i as usize % 7]);
            use Event::*;
            let event = [
                Attach(size, scale),
                Resize(size, scale),
                Rest,
                Wake,
                Hide,
                Show,
                Interrupt,
                Restore,
                Lose,
                Recover,
                Capture,
                Detach,
            ][e as usize];
            let mut reason = [0; 512];
            let code = ffi::gd_event(&mut state, e, size.width, size.height, scale.0, &mut reason)
                .unwrap();
            match l.apply(event) {
                Ok(a) => assert_eq!(
                    a,
                    [
                        Action::Configure {
                            size: Size {
                                width: state[1],
                                height: state[2]
                            },
                            scale: Scalar(state[3])
                        },
                        Action::None,
                        Action::Capture,
                        Action::DropResources,
                        Action::Rebuild {
                            generation: state[4]
                        }
                    ][code as usize]
                ),
                Err(s) => {
                    assert!(code >= 5);
                    assert_eq!(&reason[..state[5] as usize], s.as_bytes());
                }
            }
            let s = l.state();
            assert_eq!(l.generation(), state[4]);
            assert_eq!(
                state[0],
                s.attached.is_some() as u32
                    + 2 * s.resting as u32
                    + 4 * s.hidden as u32
                    + 8 * s.interrupted as u32
                    + 16 * s.lost as u32
            );
            if let Some((sz, a)) = s.attached {
                assert_eq!([sz.width, sz.height, a.0], state[1..4]);
            }
        }
    }
    println!("30000 lifecycle transitions");
}
