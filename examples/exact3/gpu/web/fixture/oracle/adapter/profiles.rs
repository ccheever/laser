// Compare frames and panic payloads with the original crate in each profile.
use exact_gpu_device::{encode, Size, SurfaceId};
use exact_gpu_web_fixture::{case, scene_at};
use std::panic::catch_unwind;

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for kind in [4, 8, 9, 255, u32::MAX] {
        let err = catch_unwind(|| case(0, kind, 0)).unwrap_err();
        let message = err
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| err.downcast_ref::<String>().map(String::as_str))
            .unwrap();
        println!("kind {kind} {message}");
    }
    for slot in [
        42_949_671,
        42_949_672,
        42_949_673,
        42_949_674,
        268_435_456,
        u32::MAX,
    ] {
        match catch_unwind(|| {
            scene_at(
                0,
                SurfaceId(0),
                Size {
                    width: 0,
                    height: 0,
                },
                slot,
            )
        }) {
            Ok(frame) => println!("slot {slot} {:?}", encode(&frame)),
            Err(err) => println!("slot {slot} {}", err.downcast_ref::<&str>().unwrap()),
        }
    }
}
