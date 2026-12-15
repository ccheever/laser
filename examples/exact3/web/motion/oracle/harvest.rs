use super::*;
#[derive(Default)]
pub struct Driver(pub probe::Motion, usize);
fn answer(r: Result<bool, EngineError>) -> Vec<u64> {
    vec![match r {
        Ok(v) => v as _,
        Err(EngineError::ClockWentBackwards) => 2,
        Err(EngineError::NonFinite) => 3,
        Err(EngineError::InvalidValueShape) => 4,
        Err(EngineError::HoldSerialExhausted) => 5,
        _ => panic!(),
    }]
}
fn ev(r: Result<Vec<GestureProgramEvent>, GestureError>) -> Vec<u64> {
    match r {
        Ok(v) => {
            let mut b = vec![1];
            b.extend(events::rows(&v));
            b
        }
        Err(GestureError::InvalidSample(_)) => vec![2],
        Err(GestureError::UnobservedSlot { node, property }) => vec![3, node, property as _],
        Err(e) => panic!("{e}"),
    }
}
impl Driver {
    pub fn call(&mut self, a: &[u64], t: &str) -> Vec<u64> {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        if a[0] == 0 {
            self.1 = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        let m = &mut self.0;
        let n = a[1];
        let time = f(a[2]);
        let p = a[3];
        let v = value(&a[4..]);
        let prop = || codec::property_from_u32(p as _).unwrap();
        let mut b = vec![1];
        match a[0] {
            0 => {}
            1 => b[0] = m.transitions(n, t) as _,
            2 => {
                let x = std::array::from_fn(|i| f(a[4 + i]));
                let speed = (a[11] != 0).then(|| value(&a[12..]));
                b = answer(
                    m.observe_with_cause(
                        n,
                        x,
                        speed,
                        if a[16] == 1 {
                            LayoutCause::Environment
                        } else {
                            LayoutCause::Application
                        },
                        time,
                    )
                    .map(|_| true),
                )
            }
            3 => b = answer(m.height(n, v.x, time).map(|_| true)),
            4 => b[0] = m.retire_height(n) as _,
            5 => m.remove(n),
            6 => m.set_visible(n, p != 0),
            7 => b[0] = m.is_visible(n) as _,
            8 => m.set_still(p != 0),
            9 => b[0] = m.is_still() as _,
            10 => match m.begin(n, prop(), v, time) {
                Ok(Some((serial, shown))) => {
                    b.push(serial);
                    b.extend(bits(shown))
                }
                Ok(None) => b[0] = 0,
                Err(e) => b = answer(Err(e)),
            },
            11 => match m.begin_pair(n, [v.x, v.y, v.z], time) {
                Ok(Some((s1, s2, shown))) => {
                    b.extend([s1, s2]);
                    b.extend(shown.map(f64::to_bits))
                }
                Ok(None) => b[0] = 0,
                Err(e) => b = answer(Err(e)),
            },
            12 => b = answer(m.update_pair(n, [v.x, v.y, v.z], time)),
            13 => b = answer(m.update(n, v, time)),
            14 => b[0] = m.track(n, time, v) as _,
            15 => b.extend(&bits(m.measured(n, time))[..2]),
            16 => b = answer(m.end(n, (p == 0).then_some(v), time)),
            17 => {
                if let Some((id, pr)) = m.held(n) {
                    b.extend([id, pr as _])
                } else {
                    b[0] = 0
                }
            }
            18 => {
                let mut out = vec![];
                b = answer(m.lower(time, &mut out).map(|_| true));
                b.extend(out.iter().map(|x| x.to_bits()))
            }
            19 => b.push(m.settle_time().unwrap_or(-1.).to_bits()),
            20 => m.pan_sample(n as _, p != 0, v.x, v.y, time),
            21 => b.extend(&bits(m.pan_release(n as _, time))[..2]),
            22 => {
                if let Some(x) = m.probe().value(n, prop()) {
                    b.extend(bits(x))
                } else {
                    b[0] = 0
                }
            }
            23 => {
                if let Some(x) = m.probe().spring_descriptor(n, prop()) {
                    b.push(x.start.to_bits());
                    b.extend(bits(x.from));
                    b.extend(bits(x.target));
                    b.extend(bits(x.velocity));
                    b.extend([
                        x.config.stiffness.to_bits(),
                        x.config.damping.to_bits(),
                        x.config.mass.to_bits(),
                    ])
                } else {
                    b[0] = 0
                }
            }
            30 => {
                let prog = match p {
                    1 => GestureProgram::sheet_detents(
                        n,
                        codec::property_from_u32(a[4] as _).unwrap(),
                        a[7..7 + a[6] as usize].iter().copied().map(f).collect(),
                        f(a[5]),
                    ),
                    2 => GestureProgram::swipe(
                        n,
                        codec::commit_direction_from_u32(a[4] as _).unwrap(),
                        f(a[6]),
                        f(a[5]),
                        (a[7] != 0).then(|| f(a[8])),
                    ),
                    3 => GestureProgram::photo_transform(n, [v.x, v.y], v.z, v.w),
                    _ => panic!(),
                };
                if let Ok(id) = m.register_gesture_program(prog) {
                    b.push(id.0 as _)
                } else {
                    b[0] = 0
                }
            }
            31 => {
                if let Ok(ids) = m.register_gesture_dsl(n, t) {
                    b.extend(ids.iter().map(|i| i.0 as u64))
                } else {
                    b[0] = 0
                }
            }
            32 => b.push(m.gesture_touch_action(n).bits() as _),
            33 => {
                b = ev(m.gesture_pointer(
                    PointerSample {
                        pointer_id: n as _,
                        phase: codec::pointer_phase_from_u32(p as _).unwrap(),
                        time_s: time,
                        x: v.x,
                        y: v.y,
                        edge: EdgeDistances {
                            leading: v.z,
                            trailing: v.w,
                        },
                    },
                    &a[9..9 + a[8] as usize],
                ))
            }
            34 => b = ev(m.gesture_advance(time)),
            35 => b.push(m.gesture_next_deadline().unwrap_or(-1.).to_bits()),
            36 => b = ev(Ok(m.remove_gesture_program(ProgramId(n as _)))),
            37 => b = ev(Ok(m.gesture_cancel_node(n))),
            _ => panic!(),
        }
        let text = t.bytes().map(|v| format!("{v:02x}")).collect::<String>();
        print!("TRACE {} {} {} {text}|", self.1, a.len(), b.len());
        for v in a.iter().chain(&b) {
            print!("{v:x} ")
        }
        println!();
        b
    }
}
