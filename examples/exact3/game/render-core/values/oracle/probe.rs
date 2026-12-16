// The generator selects either the original modules or the scratch adapter.
include!("modules.rs");
use actual as refusal;
use exact_game_core::{
    math::{Pose, Vec3},
    Camera, Lens,
};
use exact_gpu_device::VertexFormat;
use view::ORTHOGRAPHIC_DEPTH;

fn accessors(view: view::ViewMath) {
    let t = view.camera_translation();
    println!("accessors {} {:?} {:?} {:?} {:?} {:?} {}",
        view.phase().to_bits(), view.size(), view.viewport(), view.virtual_size(),
        view.matrix().map(f32::to_bits), [t.x, t.y, t.z].map(f32::to_bits), view.snapping());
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

// Feed the same failing requests through the two Rust interfaces. The K
// replay compares status codes. Here the panic type and contents must agree.
fn view_refusals() {
    use exact_game_core::math::Vec2;
    fn endpoint(v: &[u32]) -> Camera {
        let mut c = Camera::new(Pose::IDENTITY, Lens::orthographic(1.));
        let f = |i: usize| f32::from_bits(v[i]);
        c.lens = match v[10] {
            0 => Lens::orthographic(f(11)),
            1 => Lens::perspective(f(11), f(12)),
            _ => unreachable!(),
        };
        match &mut c.lens {
            Lens::Orthographic { shift, .. } | Lens::Perspective { shift, .. } => {
                *shift = Vec2::new(f(13), f(14))
            }
            _ => unreachable!(),
        }
        c
    }
    for line in include_str!("vectors.txt").lines() {
        let Some(words) = line.strip_prefix("bad_lens ") else { continue };
        let v: Vec<u32> = words.split_whitespace().map(|n| n.parse().unwrap()).collect();
        let now = endpoint(&v);
        let before = endpoint(&v[15..]);
        let size = [v[31], v[32]];
        let phase = f32::from_bits(v[30]);
        let pixel = (v[33] == 2).then_some(producer::PixelView {
            virtual_size: [v[34], v[35]],
            integer_scale: v[36] != 0,
            bars: [0; 4],
            snapping: v[37] != 0,
        });
        print!("view_refusal ");
        capture(v[39], || {
            if v[33] == 0 {
                view::ViewMath::new::<0>(&now, Some(&before), size, phase);
            } else {
                view::ViewMath::new_pixel::<0>(&now, Some(&before), size, phase, pixel);
            }
        });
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
    accessors(view::ViewMath::of(&camera, [640, 360]));
    accessors(view::ViewMath::screen([643, 361], 1.5, 0.75));
    let moved = Camera::new(
        Pose { translation: Vec3::new(-1.5, 2.5, 0.25), ..Pose::IDENTITY }, camera.lens);
    for snapping in [false, true] {
        let pixel = producer::PixelView {
            virtual_size: [16, 8], integer_scale: true, snapping, bars: [0; 4],
        };
        accessors(view::ViewMath::new_pixel::<0>(&moved, None, [101, 61], 0.375, Some(pixel)));
    }
    println!("active {}", mask(1, 0));
    view_refusals();
    sink();
    diagnostics();
}
