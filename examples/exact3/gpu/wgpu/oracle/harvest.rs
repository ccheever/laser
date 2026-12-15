// Included as a test module in a scratch copy for access to private decisions.
use super::*;
use std::cell::Cell;

#[test]
fn portable() {
    let desc = canvas_config(Size {
        width: 7,
        height: 1,
    });
    assert_eq!(desc.format, wgpu::TextureFormat::Rgba8Unorm);
    assert_eq!(desc.present_mode, wgpu::PresentMode::Fifo);
    assert_eq!(desc.alpha_mode, wgpu::CompositeAlphaMode::Opaque);
    assert_eq!(desc.color_space, wgpu::SurfaceColorSpace::Auto);
    assert!(desc.view_formats.is_empty());
    println!(
        "VECTOR wg_canvas_config()=={}",
        (u64::from(desc.desired_maximum_frame_latency) << 32) | u64::from(desc.usage.bits())
    );
    for limit in [0, 1, 4096, u32::MAX] {
        for width in [0, 1, 4096, 4097, u32::MAX] {
            for height in [0, 1, 4096, 4097, u32::MAX] {
                let answer = dimensions(Size { width, height }, limit);
                println!(
                    "VECTOR wg_canvas_size(width: {width}, height: {height}, limit: {limit})=={}",
                    answer.is_ok()
                );
                if let Err(error) = answer {
                    println!(
                        "VECTOR wg_check_reason(code: 6, id: 0, name: b\"\", expected: b{error:?})"
                    );
                }
            }
        }
    }
    window::reports();
    window::collect();
    execute::collect();
    execute::messages();
    directories();
    crate::conversions::collect();
    crate::conversions::descriptors();
    masks();
    use surfaces::{CanvasGot, CanvasStep, canvas_step};
    use wgpu::CurrentSurfaceTexture as Got;
    let configured = Cell::new(false);
    for (tag, answer) in [
        (0, CanvasGot::Success(7)),
        (1, CanvasGot::Suboptimal(7)),
        (2, CanvasGot::Outdated),
        (3, CanvasGot::Other("Timeout".to_string())),
        (4, CanvasGot::Other("Occluded".to_string())),
        (5, CanvasGot::Other("Lost".to_string())),
        (6, CanvasGot::Other("Validation".to_string())),
        (7, CanvasGot::Other("Outdated".to_string())),
    ] {
        configured.set(false);
        let action = match (
            canvas_step(answer, || configured.set(true)),
            configured.get(),
        ) {
            (CanvasStep::Draw(7), false) => 0,
            (CanvasStep::Skip(Presentation::PresentSkipped, None), true) => 1,
            (CanvasStep::Skip(Presentation::PresentSkipped, Some(_)), false) => 2,
            _ => unreachable!(),
        };
        println!("VECTOR wg_canvas(got: {tag})=={action}");
    }
    for got in [Got::Timeout, Got::Occluded, Got::Lost, Got::Validation] {
        assert!(matches!(CanvasGot::of(got), CanvasGot::Other(_)));
    }
}

#[test]
fn device_vectors() {
    answers();
    edits();
    session_vectors();
    limits();
}

#[test]
fn adapter_probe() {
    match pollster::block_on(WgpuDevice::new(Default::default())) {
        Ok(_) => println!("ADAPTER ready"),
        Err(reason) if reason.starts_with("no adapter;") => println!("ADAPTER unavailable {reason}"),
        Err(reason) => panic!("{reason}"),
    }
}

include!("dictionary.rs");
fn masks() {
    let mut random = 48763u32;
    for bits in (0..128).chain([u32::MAX, 128, 256, 0xffffffc0, 1<<31, 0xfffffffe]).chain((0..25).map(|_| {
        random = random.wrapping_mul(1664525).wrapping_add(1013904223);
        random
    })) {
        println!(
            "VECTOR wg_buffer_usage(bits: {bits})=={}",
            convert::buffer_usage(BufferUsage(bits)).bits().0[0]
        );
        println!(
            "VECTOR wg_texture_usage(bits: {bits})=={}",
            convert::texture_usage(TextureUsage(bits)).bits()
        );
    }
    for (i, s) in [SampleCount::One, SampleCount::Two, SampleCount::Four]
        .into_iter()
        .enumerate()
    {
        println!(
            "VECTOR wg_samples(ordinal: {i}, web: false)=={}",
            convert::samples(s)
        );
    }
    for (r, a) in [
        (2048,501),(2050,0),(2560,0),(1033,1),(256,256),(260,4),(129,128),
        (501,1525),(u32::MAX & !2 & !512,0),(1<<31,501),(112,80),(1032,0),
        (514,501),(384,128),
    ] {
        feature_pair(r, a);
    }
    for r in (0..12)
        .map(|i| 1 << i)
        .chain([0, 501, 1024 | 8, 65536, 514, 2560, u32::MAX])
    {
        for a in [0, 1, 5, 21, 53, 117, 245, 501] {
            feature_pair(r, a);
        }
    }
}

fn feature_pair(r: u32, a: u32) {
    for seed in [false, true] {
        let got = match convert::features_inner(Capabilities(r), unpack(a), seed) {
            Ok(x) => u64::from(pack(x)),
            Err(e) => ((ERRORS.iter().position(|&s| s == e).unwrap() + 1) as u64) << 32,
        };
        println!("VECTOR wg_features(requested: {r}, available: {a}, seed: {seed})=={got}");
    }
}

fn edits() {
    let mut device = pollster::block_on(WgpuDevice::new(Capabilities::default())).unwrap();
    upload::collect(&device.raw, &device.queue);
    let id = SurfaceId(7);
    for present in [false, true] {
        if present {
            device
                .attach(
                    id,
                    Handle::new(1, 1),
                    Size {
                        width: 1,
                        height: 1,
                    },
                )
                .unwrap()
        }
        for waiting in [false, true] {
            if waiting {
                device.waiting.push_back((
                    SubmissionId(1),
                    Frame {
                        commands: vec![],
                        bytes: vec![],
                    },
                ));
            }
            for attached in [false, true] {
                let result = match device.surface_edit(id, attached) {
                    Ok(()) => 0,
                    Err(e) if e.contains("busy") => 1,
                    Err(e) if e.contains("not attached") => 2,
                    Err(e) if e.contains("already attached") => 3,
                    other => panic!("{other:?}"),
                };
                println!(
                    "VECTOR wg_surface_edit(staged: false, waiting: {waiting}, present: {present}, attached: {attached})=={result}"
                );
            }
            device.waiting.clear();
        }
    }
    device.defer_scopes = true;
    device.submit(
        SubmissionId(2),
        &Frame {
            commands: vec![],
            bytes: vec![],
        },
    );
    assert!(device.surface_edit(id, true).unwrap_err().contains("busy"));
    println!(
        "VECTOR wg_surface_edit(staged: true, waiting: false, present: true, attached: true)==1"
    );
}

fn session_vectors() {
    let empty = Frame {
        commands: vec![],
        bytes: vec![],
    };
    let mut d = pollster::block_on(WgpuDevice::new(Capabilities::default())).unwrap();
    for flags in 0u32..128 {
        let has = |bit: u32| flags & (1u32 << bit) != 0;
        d.defer_scopes = true;
        if has(1) {
            d.submit(SubmissionId(12), &empty)
        }
        if has(2) {
            d.waiting.push_back((SubmissionId(3), empty.clone()))
        }
        if has(0) {
            d.reply(ReplyBody::Committed)
        }
        if has(3) {
            d.errors
                .push((SubmissionId(1), 0, Box::pin(std::future::pending())))
        }
        d.unread
            .store(has(6) as usize, std::sync::atomic::Ordering::Release);
        d.readbacks
            .store(has(5) as usize, std::sync::atomic::Ordering::Release);
        upload::set_flight(&mut d.uploads, has(4));
        println!(
            "VECTOR wg_pending(replies: {}, staged: {}, waiting: {}, errors: {}, uploads: {}, readbacks: {}, unread: {})=={}",
            has(0),
            has(1),
            has(2),
            has(3),
            has(4),
            has(5),
            has(6),
            d.pending()
        );
        d.staged = None;
        d.waiting.clear();
        d.replies.clear();
        d.errors.clear();
    }
    for generation in [1, 2, u32::MAX - 1, u32::MAX] {
        for loss in 0..3 {
            d.table.generation = generation;
            d.lost = loss != 0;
            d.simulated = loss == 1;
            let next = if d.recover().is_ok() {
                d.generation()
            } else {
                0
            };
            println!(
                "VECTOR wg_generation(generation: {generation}, loss: {loss}, physical: false)=={next}"
            );
        }
    }
    let mut d = pollster::block_on(WgpuDevice::new(Default::default())).unwrap();
    d.defer_scopes = true;
    for id in [70, 20, 99] {
        d.submit(SubmissionId(id), &empty)
    }
    d.simulate_loss();
    d.simulate_loss();
    let cancelled: Vec<_> = d
        .poll()
        .into_iter()
        .map(|r| match r.body {
            ReplyBody::Refused(e)
                if e.reason == "device lost before commit; fix: recover and resubmit" =>
            {
                r.submission.0
            }
            ReplyBody::DeviceLost { generation: 1 } => 0,
            _ => panic!(),
        })
        .collect();
    assert_eq!(cancelled.len(), 4);
    println!(
        "VECTOR wg_cancel_trace(first: 70, second: 20, third: 99, a: {}, b: {}, c: {}, last: {})",
        cancelled[0], cancelled[1], cancelled[2], cancelled[3]
    );
}

fn limits() {
    let d = pollster::block_on(WgpuDevice::new(Capabilities::default())).unwrap();
    let limits = wgpu::Limits {
        max_texture_dimension_2d: 32,
        max_texture_array_layers: 8,
        max_buffer_size: 1024,
        ..Default::default()
    };
    let texture = Handle::new(0, 1);
    for width in [0, 1, 16, 32, 33] {
        for height in [0, 1, 4, 5, 16, 32, 33] {
            for layers in [0, 8, 9] {
                let mut frame = Frame {
                    commands: vec![Command::CreateTexture(
                        texture,
                        TextureDesc {
                            size: Size { width, height },
                            format: Format::Rgba16Float,
                            usage: TextureUsage::COPY_SRC,
                            samples: SampleCount::One,
                            layers,
                        },
                    )],
                    bytes: vec![],
                };
                let code = match d.check_limits(&frame, &limits) {
                    Ok(()) => 0,
                    Err(e) if e.reason.starts_with("texture array layers") => 2,
                    Err(e) if e.reason.starts_with("resource exceeds") => 1,
                    other => panic!("{other:?}"),
                };
                println!(
                    "VECTOR wg_dimensions(width: {width}, height: {height}, layers: {layers}, dimension: 32, max_layers: 8)=={code}"
                );
                if code == 0 && layers == 0 {
                    frame
                        .commands
                        .push(Command::ReadTexture { texture, into: 1 });
                    println!(
                        "VECTOR wg_read_limit(width: {width}, height: {height}, fmt: 6, limit: 1024)=={}",
                        d.check_limits(&frame, &limits).is_ok()
                    );
                }
            }
        }
    }
    for size in [0, 1, 1023, 1024, 1025, u64::MAX] {
        let f = Frame {
            commands: vec![Command::CreateBuffer(
                Handle::new(0, 1),
                BufferDesc {
                    size,
                    usage: BufferUsage::COPY_DST,
                },
            )],
            bytes: vec![],
        };
        println!(
            "VECTOR wg_limit(size: {size}, limit: 1024)=={}",
            d.check_limits(&f, &limits).is_ok()
        );
    }
}

fn directories() {
    let mut map = BTreeMap::new();
    let mut seed = 15827u32;
    for i in 0..80 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let id = match i {
            0 => 0,
            1 => u32::MAX,
            2 => 1,
            3 => 256,
            4 => 65536,
            _ => seed % 16,
        };
        let keys: String = map
            .keys()
            .flat_map(|k: &u32| k.to_be_bytes())
            .map(|v| format!("\\x{v:02x}"))
            .collect();
        let key: String = id
            .to_be_bytes()
            .iter()
            .map(|v| format!("\\x{v:02x}"))
            .collect();
        let slot = map.range(..id).count() as u64;
        let answer = (slot << 32) | u64::from(map.contains_key(&id));
        println!(
            "VECTOR wg_find(keys: b\"{keys}\", key: b\"{key}\", count: {})=={answer}",
            map.len()
        );
        if i % 3 == 2 {
            map.remove(&id);
        } else {
            map.insert(id, i);
        }
    }
}

fn answers() {
    let mut device = pollster::block_on(WgpuDevice::new(Default::default())).unwrap();
    for id in [0, 7, 10, 100, 4294967295] {
        let surface = SurfaceId(id);
        for code in [2, 3, 1] {
            let error = match code {
                2 => device.detach(surface),
                3 => {
                    let size = Size {
                        width: 1,
                        height: 1,
                    };
                    device.attach(surface, Handle::new(1, 1), size).unwrap();
                    device.attach(surface, Handle::new(2, 1), size)
                }
                _ => {
                    device.waiting.push_back((
                        SubmissionId(1),
                        Frame {
                            commands: vec![],
                            bytes: vec![],
                        },
                    ));
                    let got = device.detach(surface);
                    device.waiting.clear();
                    got
                }
            }
            .unwrap_err();
            println!(
                "VECTOR wg_check_reason(code: {code}, id: {id}, name: b\"\", expected: b{error:?})"
            );
        }
        device.detach(surface).unwrap();
    }
    use surfaces::{CanvasGot, CanvasStep, canvas_step};
    for name in ["Timeout", "Validation", "Lost", "Occluded", "Outdated", ""] {
        let CanvasStep::Skip(_, Some(error)) =
            canvas_step(CanvasGot::<u32>::Other(name.into()), || unreachable!())
        else {
            panic!()
        };
        println!("VECTOR wg_check_reason(code: 4, id: 0, name: b{name:?}, expected: b{error:?})");
    }
}
