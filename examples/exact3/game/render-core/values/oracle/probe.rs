// The generator selects either the original modules or the scratch adapter.
include!("modules.rs");
use actual as refusal;
use exact_game_core::{
    math::{Pose, Vec3},
    Camera, Lens,
};
use exact_gpu_device::VertexFormat;
mod schedule {
    pub fn screen_matrix(_: [u32; 2], _: f32) -> [f32; 16] {
        unreachable!()
    }
}

fn capture(id: u32, call: impl FnOnce() + std::panic::UnwindSafe) {
    let e = std::panic::catch_unwind(call).unwrap_err();
    if let Some(typed) = e.downcast_ref::<actual::Refusal>() {
        println!("delivery {id} {typed:?}");
    } else if let Some(text) = e.downcast_ref::<String>() {
        println!("development {id} {text:?}");
    } else {
        println!("development {id} {:?}", e.downcast_ref::<&str>().unwrap());
    }
}

fn sink() {
    use wire::Argument::*;
    let r = wire::Refusal {
        code: "E0200",
        arguments: vec![
            Unsigned(u64::MAX),
            Float(0x7fc00001),
            Signed(i64::MIN),
            Text(""),
            Owned("é".repeat(256)),
            Nested(Box::new(wire::Refusal {
                code: "E0007",
                arguments: vec![Float64(0x7ff8000000000001), Formats(vec![])],
            })),
            Formats(vec![0, 1, 2, 3, 4, 5, 255]),
        ],
    };
    for stop in 0.. {
        let mut chunks = vec![];
        let result = r.write(|chunk| {
            chunks.push(chunk.to_vec());
            if chunks.len() == stop + 1 {
                Err("full")
            } else {
                Ok(())
            }
        });
        println!("sink {result:?} {chunks:?}");
        if result.is_ok() {
            break;
        }
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let list = looks::list();
    println!(
        "{:?} {:?} {} {} {} {}",
        list.id,
        list.name,
        list.path,
        list.looks.len(),
        list.looks[0].name,
        list.looks[0].id
    );
    let p = looks::Place(Pose::IDENTITY);
    println!("equal {}", p == p.clone());
    println!(
        "names {} {} {} {}",
        actual::role_name(Role::Color),
        actual::role_name(Role::DepthOnly),
        actual::sampled_name(Sampled::Color),
        actual::sampled_name(Sampled::Depth)
    );
    println!(
        "layout {}",
        actual::VertexFormats(&[VertexFormat::Float32, VertexFormat::Unorm8x4])
    );
    let camera = Camera::new(Pose::IDENTITY, Lens::orthographic(8.));
    let mixed = view::camera_at(&camera, None, 0.375);
    let v = view::ViewMath::of(&mixed, [600, 300]).mirrored(true);
    println!("view {:?} {:?}", v.matrix(), v.project(Vec3::Y));
    println!("pair {:?}", v.project_2d_pair(Vec3::X, Vec3::Y, 0.25, true));
    for virtual_pixels in [false, true] {
        println!(
            "space {:?}",
            v.project_2d(Vec3::X, Vec3::Y, 0.25, true, virtual_pixels)
        );
    }
    println!("active {}", mask(1, 0));
    sink();
    diagnostics();
}
