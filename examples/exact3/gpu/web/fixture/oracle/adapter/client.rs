use exact_gpu_device::{encode, Size, SurfaceId};
use exact_gpu_web_fixture::{case, scene, scene_at};

fn main() {
    let size = Size {
        width: 256,
        height: 256,
    };
    assert_eq!(
        encode(&scene(7)),
        encode(&scene_at(7, SurfaceId(0), size, 0))
    );
    println!("case passed");
    for kind in [0, 1, 2, 3, 5, 6, 7] {
        assert!(!case(7, kind, 10_000).commands.is_empty());
        println!("case passed");
    }
    for kind in [4, u32::MAX] {
        assert!(std::panic::catch_unwind(|| case(0, kind, u32::MAX)).is_err());
        println!("case passed");
    }
    assert!(std::panic::catch_unwind(|| scene_at(7, SurfaceId(0), size, 42_949_673)).is_err());
    println!("case passed");
    assert!(std::panic::catch_unwind(|| case(0, 3, u32::MAX)).is_err());
    println!("case passed");
}
