#![allow(dead_code, unused_imports)]
include!(env!("MODELS"));
#[path = "adapter/lib.rs"]
mod port;
use std::hint::black_box;

fn convert(m: Model) -> port::Model {
    port::Model {
        vertices: m
            .vertices
            .into_iter()
            .map(|v| port::Vertex {
                position: v.position,
                colour: v.colour,
            })
            .collect(),
        indices: m.indices,
        parts: m
            .parts
            .into_iter()
            .map(|p| port::Part {
                indices: p.indices,
                pose: p.pose,
                tint: p.tint,
            })
            .collect(),
    }
}
fn outcome(f: impl FnOnce() -> u32 + std::panic::UnwindSafe) -> Result<u32, String> {
    std::panic::catch_unwind(f).map_err(|p| {
        if let Some(text) = p.downcast_ref::<String>() {
            text.clone()
        } else {
            p.downcast_ref::<&str>()
                .expect("unexpected panic")
                .to_string()
        }
    })
}
fn main() {
    let templates = models();
    let mut x = 0x31415926u32;
    let mut n = 0u32;
    let mut accepted = 0u32;
    let hook = std::panic::take_hook();
    for i in 0..1_000_000u32 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut m = templates[(x % 3) as usize].clone();
        let k = (x as usize >> 8) % m.parts.len();
        m.parts[k].tint = x.to_le_bytes();
        let limit = m.indices.len() as u32;
        m.vertices[0].position.x = f32::from_bits(x);
        match i % 16 {
            1 => m.indices[0] = m.vertices.len() as u32,
            2 => m.parts.clear(),
            3 => m.parts[k].indices = 0..0,
            4 => m.parts[k].indices = 1..0,
            5 => m.parts[k].indices = 0..limit + 1,
            6 => m.parts[k].indices = 0..limit - 1,
            7 => {
                m.indices[0] = u32::MAX;
                m.parts.clear()
            }
            8 => m.parts[k].indices = (x % 7)..((x >> 10) % 21),
            9 => m.indices.clear(),
            10 if i % 4096 == 10 => m.parts.resize(
                if x & 0x80000000 == 0 { 256 } else { 257 },
                m.parts[0].clone(),
            ),
            _ => {}
        }
        let p = convert(m.clone());
        if i == 0 {
            std::panic::set_hook(Box::new(|_| {}));
        }
        let left = outcome(|| Meshes::new().linear().model(m).0);
        let right = outcome(|| port::Meshes::new().linear().model(p).0);
        if left != right {
            std::panic::set_hook(hook);
            panic!("model input {i}, generator word {x:08x}, part {k}, Rust {left:?}, K {right:?}");
        }
        accepted += u32::from(left.is_ok());
        n += 1;
    }
    std::panic::set_hook(hook);
    assert!(accepted > 0 && accepted < n);
    let frames = rendered();
    let times = [64, 256, 512, 1024, 2048].map(stress);
    println!("{{\"model\":{n},\"frames\":{frames},\"stress_ns\":{times:?}}}");
}

include!("scene.rs");
struct PortShelf;
impl Game for PortShelf {
    type Args = u32;
    fn registration() -> Registration {
        Registration::new()
            .list(list())
            .list(port::list())
            .list(exact_game_render_core::list())
    }
    fn setup(w: &mut World, n: &u32) {
        Shelf::setup(w, n);
    }
    fn tick(_: &mut World, _: &Input, _: &u32) {}
    fn view(w: &Read, v: &mut ViewTick) {
        Shelf::view(w, v);
    }
    fn present(w: &Read, p: &mut Present, _: &Settings) {
        p.each::<Item>(w, |_, it, out| {
            out.look(port::Mesh {
                model: port::ModelId(0),
                tint: it.tint.to_le_bytes(),
            });
        });
        p.global(|out| {
            let wash = out.resource::<Wash>(w).tint;
            if wash != 0 {
                out.instance("wash").look(port::PartTint {
                    model: port::ModelId(0),
                    part: 0,
                    tint: wash.to_le_bytes(),
                });
            }
        });
    }
}
fn rendered() -> usize {
    let mut seed = 0u32;
    let mut count = 0;
    for i in 0..512 {
        let mut m = triangle(seed);
        let tint = if i == 0 {
            u32::from_le_bytes([217, 255, 255, 255])
        } else {
            seed
        };
        let wash = if i % 2 == 0 { 0 } else { seed.rotate_left(11) };
        if i > 0 {
            m.parts[0].tint = seed.rotate_left(3).to_le_bytes();
            m.vertices[0].colour = seed.rotate_left(7).to_le_bytes();
        }
        let expected = original_triangle(m.clone(), tint, wash);
        let mut meshes = port::Meshes::new();
        meshes.model(convert(m));
        let mut renderer = Renderer::new(Capabilities::default(), 1, 1);
        renderer.add(meshes);
        let actual = render_triangle::<PortShelf>(renderer, tint, wash);
        assert_eq!(
            expected, actual,
            "triangle {i}, seed {seed:08x}, tint {tint:08x}, wash {wash:08x}"
        );
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        count += 1;
    }
    count
}

mod native {
    include!(env!("PORT_ABI"));
}

// A full material table on 256-part models, visited out of order. The
// second transaction transfers every claim. The third releases them all.
fn stress(n: usize) -> u128 {
    let mut models = vec![];
    for first in (0..n).step_by(256) {
        models.extend([
            0,
            0,
            u32::try_from(first).unwrap(),
            u32::try_from((n - first).min(256)).unwrap(),
        ]);
    }
    let mut p = vec![0; 25 * n];
    let mut pool = vec![];
    let mut elapsed = 0;
    for step in 0..3 {
        let mut rows = Vec::new();
        for j in 0..n {
            let id = (j * 31 + 1) % n;
            let name = u32::try_from(id).unwrap();
            let slot = (id + step) % n;
            rows.extend([
                u32::try_from(pool.len()).unwrap(),
                u32::try_from(slot / 256).unwrap(),
                u32::try_from(slot % 256).unwrap(),
                name + 1,
                0,
                u32::from(step != 2),
            ]);
            pool.extend(4u32.to_le_bytes());
            pool.extend(name.to_be_bytes());
        }
        let mut work = vec![0; pool.len() + n + 1];
        let mut log = vec![0; 4 * n + 3];
        let start = std::time::Instant::now();
        assert_eq!(
            native::gmsh_tokens(&pool, &mut rows, &mut work).unwrap() as usize,
            n
        );
        assert_eq!(
            native::gmsh_sync(
                &[0; 7],
                &models,
                &mut p,
                &[],
                &rows,
                42,
                &mut log,
                &mut work
            )
            .unwrap(),
            0
        );
        let used = native::gmsh_collect(&mut pool, &mut p, &mut work).unwrap() as usize;
        elapsed += start.elapsed().as_nanos();
        pool.truncate(used);
        assert_eq!(used, if step == 2 { 0 } else { n * 8 });
        for j in 0..n {
            let id = (j * 31 + 1) % n;
            assert_eq!(rows[j * 6 + 4] as usize, id);
            let slot = (id + step) % n;
            let token = p[slot * 25 + 14] as usize;
            if step == 2 {
                assert_eq!((token, p[slot * 25 + 10]), (0, 0));
            } else {
                assert_eq!(token, j * 8 + 1);
                assert_eq!(p[slot * 25 + 10] as usize, id + 1);
            }
        }
    }
    elapsed
}
