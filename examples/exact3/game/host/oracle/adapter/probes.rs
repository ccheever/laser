//! Extra public API checks compiled against both stock and integrated host.
use exact_game_host::*;
use std::fmt::Write;
use std::num::NonZeroU32;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;

fn hz() -> NonZeroU32 {
    NonZeroU32::new(100_000_000).unwrap()
}

#[test]
fn retry_after_callback_unwind() {
    for panic_in_stop in [false, true] {
        let payload = Rc::new(7);
        let mut q = InputQueue::default();
        q.admit(Input::Device {
            at: HostTime(1),
            event: payload.clone(),
        })
        .unwrap();
        q.admit(Input::Post {
            at: HostTime(2),
            text: "a",
        })
        .unwrap();
        let panic = catch_unwind(AssertUnwindSafe(|| {
            q.run_until(
                HostTime(3),
                hz(),
                1,
                |_, _| {
                    if !panic_in_stop {
                        panic!("tick")
                    }
                    Ok(())
                },
                || panic!("stop"),
            )
            .unwrap();
        }));
        assert!(panic.is_err());
        assert_eq!(
            q.occupancy(),
            Occupancy {
                entries: 2,
                post_bytes: 1
            }
        );
        assert_eq!(Rc::strong_count(&payload), 2);
        q.release_devices(|_| true);
        let counts=q.run(HostTime(3),hz(),1,|_,batch| {
            assert_eq!(batch.len(),2);
            assert!(matches!(&batch[0].1,Message::Device{event,released:true} if Rc::ptr_eq(event,&payload)));
            assert_eq!(batch[1].1,Message::Post("a".into()));
            Ok(())
        }).unwrap();
        assert_eq!(
            counts,
            Counts {
                admitted: 2,
                clamped: 0
            }
        );
        assert_eq!(Rc::strong_count(&payload), 1);
    }
}

#[test]
fn tier_edge() {
    assert_eq!(RenderScale::from_factor(0.7), Ok(RenderScale::Medium));
}

#[test]
fn old_envelope_refuses_focus() {
    assert!(InputQueue::<()>::restore(&[1, 255, 255, 255, 255]).is_err());
}

#[test]
fn whole_forces_same_fields() {
    let mut r = Record::default();
    let mut out = String::new();
    let item = Rc::new(1);
    for expected in [Some(1), None, Some(2)] {
        if expected == Some(2) {
            r.whole();
            assert_eq!(Rc::strong_count(&item), 1);
        }
        let result = r.write(item.clone(), "field", &mut out, |w| {
            assert!(expected.is_some());
            w.write_str("{}")
        });
        assert_eq!(result, Ok(expected));
    }
}

#[test]
fn two_pixel_floor() {
    let v = ViewFacts {
        points: [1.5, 10.],
        scale: 1.,
        safe: [0.; 4],
    };
    assert_eq!(RenderScale::Min.scale_view_facts(v), Ok((v, [2, 10])));
}

#[test]
fn stopped_run_keeps_release() {
    let mut q = InputQueue::default();
    q.admit(Input::Post {
        at: HostTime(10),
        text: "first",
    })
    .unwrap();
    q.admit_released(HostTime(20), 42).unwrap();
    let counts = q
        .run_until(
            HostTime(20),
            hz(),
            2,
            |_, batch| {
                assert_eq!(batch, &[(HostTime(10), Message::Post("first".into()))]);
                Ok(())
            },
            || true,
        )
        .unwrap();
    assert_eq!(counts.admitted, 1);
    assert_eq!(q.occupancy().entries, 1);
    q.run(HostTime(20), hz(), 1, |_, batch| {
        assert_eq!(
            batch,
            &[(
                HostTime(20),
                Message::Device {
                    event: 42,
                    released: true
                }
            )]
        );
        Ok(())
    })
    .unwrap();
}

#[test]
fn empty_origin() {
    assert_eq!(Origin::read("\x01origin:\x01"), (Origin::Device, ""));
}

#[test]
fn only_loss_can_use_last_slot() {
    let mut q = InputQueue::<()>::default();
    let gain = || Input::Focus {
        at: HostTime(0),
        focused: true,
    };
    for _ in 0..64 {
        q.admit(gain()).unwrap()
    }
    assert_eq!(
        q.admit(gain()),
        Err(Refusal("input queue full; retry after a tick".into()))
    );
    q.admit(Input::Focus {
        at: HostTime(0),
        focused: false,
    })
    .unwrap();
}

#[test]
fn near_plane_is_visible() {
    let mut m = [0.; 16];
    for i in [0, 5, 10] {
        m[i] = 1.;
    }
    m[15] = 1.0000001e-5;
    let a = project_world_anchor(7, [0.; 3], m, [1280., 800.]);
    assert!(a.visible && a.depth == 0.);
}

#[test]
fn infinite_inset() {
    for i in 0..4 {
        let mut v = ViewFacts {
            points: [390., 844.],
            scale: 2.,
            safe: [1.; 4],
        };
        v.safe[i] = f32::INFINITY;
        assert!(v.pixels().is_err());
    }
}

#[test]
fn public_conversions() {
    use exact_gpu_device::Capabilities;
    let failed = Failed::from(Refusal("x".into()));
    assert_eq!(failed.inputs, Counts::default());
    assert_eq!(failed.why.0, "x");
    let mut px = [1, 2, 3, 4];
    rgba_readback(Format::Bgra8Unorm, &mut px).unwrap();
    assert_eq!(px, [3, 2, 1, 4]);
    assert_eq!(
        place(HostTime(20), hz(), 2, HostTime(10)).unwrap().offset,
        1
    );
    let mut m = [0.; 16];
    for i in [0, 5, 10, 15] {
        m[i] = 1.;
    }
    let table = AnchorTable::project_all(2, [(7, [0.; 3]), (8, [1.; 3])], m, [20., 16.]);
    let a = table.get(8).unwrap();
    assert!(a.visible && a.screen_x == 20. && a.screen_y == 0.);
    assert_eq!(RenderScale::Low.factor().to_bits(), 0.65f32.to_bits());
    assert_eq!(RenderScale::from_thermal(Level::Critical), RenderScale::Min);
    assert_eq!(pressure_max_hz(Level::Serious, Level::Fair, hz()).get(), 30);
    let h = WorldHaptic::new(3, 0.3, -0.);
    assert_eq!(
        (h.kind, h.intensity, h.sharpness.to_bits()),
        (3, 0.3, (-0f32).to_bits())
    );
    let mut requests = Vec::new();
    let (device, caps) = negotiate_capabilities(Capabilities(1), Capabilities(2), |c| {
        requests.push(c.0);
        if c.0 == 1 {
            Ok(c.0)
        } else {
            Err(())
        }
    })
    .unwrap();
    assert_eq!(requests, [3, 1]);
    assert_eq!((device, caps.0), (1, 1));
    let mut q = InputQueue::<()>::default();
    q.admit(Input::Post {
        at: HostTime(5),
        text: "a",
    })
    .unwrap();
    assert!(!q.is_empty());
    assert_eq!(q.snapshot().unwrap(), [129, 1, 0, 0, 0, b'a']);
}

#[test]
fn nul_origin() {
    for (word, body) in [("\0", 10), ("", 9), ("\x02", 10), ("wake\0", 14)] {
        let text = format!("\x01origin:{word}\x01tail");
        assert_eq!(Origin::read(&text), (Origin::Device, &text[body..]));
    }
    let text = "\x01origin:\0";
    assert_eq!(Origin::read(text), (Origin::App, text));
}

#[test]
fn finite_edge() {
    for bits in [0x7effffff, 0x7f000000, 0x7f7fffff, 0x7f800000, 0x7fc00000] {
        let v = ViewFacts {
            points: [12., 8.],
            scale: 2.,
            safe: [f32::from_bits(bits), 0., 0., 0.],
        };
        assert_eq!(v.pixels().ok(), (bits < 0x7f800000).then_some([24, 16]));
    }
    let mut m = [0.; 16];
    for i in [0, 5, 10, 11] {
        m[i] = 1.;
    }
    let a = project_world_anchor(7, [0., 0., f32::MAX], m, [1280., 800.]);
    assert!(a.visible);
    assert_eq!((a.screen_x, a.screen_y, a.depth), (640., 400., 1.));
}

#[test]
fn spanning_origin() {
    const SPAN: usize = 1 << 20;
    let prefix = "\x01origin:";
    let mut text = format!("{prefix}{}🦀", "x".repeat(SPAN - prefix.len() - 1));
    text.push_str(&"y".repeat(SPAN));
    text.push_str("\0\x01tail");
    assert_eq!(Origin::read(&text), (Origin::Device, "tail"));
    let open = &text[..text.len() - 5];
    assert_eq!(Origin::read(open), (Origin::App, open));
    assert_eq!(
        Origin::read(&format!("{prefix}tool\x01{text}")),
        (Origin::Tool, text.as_str())
    );
    let plain = "a".repeat(SPAN + 1);
    assert_eq!(Origin::read(&plain), (Origin::App, plain.as_str()));
}

#[test]
fn spanning_buffers() {
    let count = (1 << 18) + 1;
    let mut pixels = [1, 2, 3, 4].repeat(count);
    pixels.push(5);
    let before = pixels.clone();
    assert!(rgba_readback(Format::Bgra8Unorm, &mut pixels).is_err());
    assert_eq!(pixels, before);
    pixels.pop();
    rgba_readback(Format::Bgra8Unorm, &mut pixels).unwrap();
    assert!(pixels.chunks_exact(4).all(|p| p == [3, 2, 1, 4]));
    let name = "🦀".repeat(count);
    let mut q = InputQueue::<()>::default();
    assert_eq!(
        q.admit(Input::Post {
            at: HostTime(0),
            text: &name
        }),
        Err(Refusal(
            "post bytes full; shorten or retry after a tick".into()
        ))
    );
    assert!(q.is_empty() && InputQueue::<()>::restore(name.as_bytes()).is_err());
    let mut out = "keep".to_owned();
    let mut r = Record::default();
    let result = r.write(1, &name, &mut out, |w| w.write_str(&name));
    assert_eq!(
        result,
        Err(Refusal(format!(
            "{name} exceeds the record bound; shorten its value"
        )))
    );
    assert_eq!(out, "keep");
    assert_eq!(
        r.write(1, &name, &mut out, |w| w.write_str("ok")),
        Ok(Some(1))
    );
    assert_eq!(out, "ok");
}

#[test]
fn spanning_anchor_table() {
    let mut m = [0.; 16];
    for i in [0, 5, 10, 15] {
        m[i] = 1.;
    }
    for n in [4095, 4096, 4097] {
        let items = (0..n).map(|id| (id, [0.; 3])).chain([(1, [1.; 3])]);
        let table = AnchorTable::project_all(2, items, m, [20., 16.]);
        assert_eq!(table.frame_index, 2);
        assert_eq!(table.anchors.len(), (n + 1) as usize);
        assert_eq!(table.get(1).unwrap().screen_x, 10.);
        assert_eq!(table.get(n - 1).unwrap().id, n - 1);
        assert!(table.get(n).is_none());
    }
}
