use ash::vk;
use std::io::Write;
#[path = "../src/ffi/model.rs"]
mod model;
mod profile_tests {
    pub const VULKAN_11_API: u32 = vk::make_api_version(0, 1, 1, 128);
    use super::vk;
    thread_local! {pub static NAME:std::cell::RefCell<Option<String>>=const{std::cell::RefCell::new(None)};}
    thread_local! {pub static READS:std::cell::Cell<u64>=const{std::cell::Cell::new(0)};}
    pub fn restriction() -> Option<String> {
        READS.with(|n| n.set(n.get() + 1));
        NAME.with(|n| n.borrow().clone())
    }
}
mod trace {
    thread_local! {pub static N:std::cell::Cell<u64>=const{std::cell::Cell::new(0)};}
    pub fn injected() {
        N.with(|n| n.set(n.get() + 1))
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Path {
    Legacy,
    Core,
}
mod resources {
    pub struct Image {
        pub format: ash::vk::Format,
    }
    pub struct Group {
        pub linear_sampler: bool,
        pub images: Vec<Image>,
    }
}
mod convert {
    pub fn format(f: ash::vk::Format) -> ash::vk::Format {
        f
    }
}

fn matched(bits: u64) -> model::Matched {
    let bit = |i: u32| bits & (1u64 << i) != 0;
    model::Matched {
        engine: bit(0),
        maintenance5: bit(1),
        rendering: bit(2),
        barriers: bit(3),
        features: bit(4),
        feedback: bit(5),
        states: bit(6),
        modules: bit(7),
        layout: bit(8),
        log: bit(9),
    }
}
fn flags(m: model::Matched) -> u64 {
    [
        m.engine,
        m.maintenance5,
        m.rendering,
        m.barriers,
        m.features,
        m.feedback,
        m.states,
        m.modules,
        m.layout,
        m.log,
    ]
    .into_iter()
    .enumerate()
    .fold(0, |a, (i, b)| a | ((b as u64) << i))
}
#[test]
fn per_thread() {
    let mut file = std::fs::File::create(std::env::var_os("GV_FLOW").unwrap()).unwrap();
    let mut q = vec![0u64; 14];
    let mut next = |op: u64, value: u64, code: i32, name: &str| {
        let mut bytes = [0; 16];
        bytes[..name.len().min(16)].copy_from_slice(&name.as_bytes()[..name.len().min(16)]);
        profile_tests::NAME.with(|n| *n.borrow_mut() = Some(name.into()));
        q.truncate(14);
        if op == 10 {
            for i in 0..3 {
                q.push(if value & (1 << i) != 0 { 37 } else { 1 << 32 })
            }
        }
        q[0] = op;
        q[10] = value;
        q[11] = name.len() as u64;
        q[12] = u64::from_le_bytes(bytes[..8].try_into().unwrap());
        q[13] = u64::from_le_bytes(bytes[8..].try_into().unwrap());
        writeln!(
            file,
            "start {}",
            q.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
        )
        .unwrap();
        let mut drained = None;
        let mut printed = false;
        let mut reads = 0;
        match op {
            1 => model::select(if value == 0 {
                None
            } else {
                Some(model::MODELS[value as usize - 1])
            }),
            2 => model::match_reference(matched(value)),
            3 => model::open_cold(value != 0),
            4 => model::truncate_fence_serials(value != 0),
            5 => model::refuse_saved_cache(vk::Result::from_raw(code)),
            6 => drained = model::refused_saved_cache(),
            7 => model::render_pass(&[], if value == 0 { Path::Legacy } else { Path::Core }),
            8 => (),
            9 => model::matched().log(|| {
                printed = true;
                "device Δ".into()
            }),
            10 => {
                let groups: Vec<_> = q[14..]
                    .iter()
                    .map(|&x| resources::Group {
                        linear_sampler: true,
                        images: if x == 1 << 32 {
                            vec![]
                        } else {
                            vec![resources::Image {
                                format: vk::Format::from_raw(x as i32),
                            }]
                        },
                    })
                    .collect();
                profile_tests::READS.with(|n| n.set(0));
                model::sampling(groups.iter());
                reads = profile_tests::READS.with(|n| n.get());
            }
            _ => unreachable!(),
        }
        let mut fields = vec![
            (2, flags(model::matched())),
            (3, model::cold() as u64),
            (4, model::truncated_fence_serials() as u64),
            (7, model::first_render_passes()),
            (9, trace::N.with(|n| n.get())),
        ];
        if op == 10 {
            fields.push((10, reads))
        } else {
            fields.push((8, model::selected().map_or(0, |m| 1 + m as u64)))
        }
        if op == 9 {
            fields.push((10, printed as u64));
            fields.push((
                11,
                if printed {
                    u64::from_le_bytes(*b"handed: ")
                } else {
                    0
                },
            ));
            fields.push((12, if printed { 10 } else { 0 }));
        }
        if op == 6 {
            fields.push((10, drained.is_some() as u64));
            fields.push((11, drained.map_or(0, |r| r.as_raw() as u32 as u64)));
        }
        assert_eq!(
            runtime_bridge::gv_model_next(&mut q, 0, code).unwrap(),
            90,
            "request mismatch {q:?}"
        );
        assert_eq!(q[0], 90);
        for &(i, v) in &fields {
            assert_eq!(q[i], v, "op={op} value={value} name={name} field={i}")
        }
        writeln!(
            file,
            "step 0|{code}|90|{}.",
            fields
                .iter()
                .map(|(i, v)| format!("{i}={v}"))
                .collect::<Vec<_>>()
                .join(",")
        )
        .unwrap();
    };
    for i in [0, 1, 2, 3, 4, 0] {
        next(1, i, 0, "");
        for images in 0..8 {
            next(10, images, 0, "minimum11")
        }
        for s in [
            "adreno620",
            "minimum11",
            "render_pass1",
            "narrow_formats",
            "",
            "ADRENO620",
            "minimum11\0",
            "narrow_formats!!",
            "unrecognized model",
        ] {
            next(8, 0, 0, s);
        }
        next(7, 0, 0, "");
        next(7, 1, 0, "");
    }
    for i in [0, 1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1023, 0] {
        next(2, i, 0, "");
        next(9, 0, 0, "")
    }
    for op in [3, 4] {
        for b in [1, 0, 1] {
            next(op, b, 0, "")
        }
    }
    next(6, 0, 0, "");
    for code in [-4, i32::MIN, i32::MAX, 0, 2] {
        next(5, 0, -1, "");
        next(5, 0, code, "");
        next(6, 0, 0, "minimum11");
        next(6, 0, 0, "");
    }
}
