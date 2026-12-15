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
        .run_until(HostTime(20), hz(), 2, |_, _| Ok(()), || true)
        .unwrap();
    assert_eq!(counts.admitted, 1);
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
