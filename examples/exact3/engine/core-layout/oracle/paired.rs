// Appended only in the two release benchmark trees. Both sides execute
// the same Rust surface and consume the same returned values.
pub fn driver_bench(name: &str) {
    use core::task::Poll;
    use std::{hint::black_box, time::Instant};
    fn run(n: usize, mut step: impl FnMut(usize) -> usize) {
        for i in 0..n / 10 {
            black_box(step(black_box(i)));
        }
        let start = Instant::now();
        let mut total = 0usize;
        for i in 0..n {
            total = total.wrapping_add(black_box(step(black_box(i))));
        }
        println!("{n} {} {total}", start.elapsed().as_nanos());
    }
    let id = SlotId::initial(1);
    let style = ComputedStyle::default();
    let text = "ab\n".repeat(2731);
    match name {
        "sections" => run(250, |_| {
            let input = black_box([19 + 256, 20, 17 + 512, 16, 18 + 768, 20, 20, 19, 17]);
            table::section_order(&input).into_iter().fold(0usize, |sum, word| {
                sum.wrapping_mul(31).wrapping_add(word as usize)
            })
        }),
        "sizes" => {
            let mut d = inspectable_driver();
            d.begin();
            for slot in 1..=32 {
                assert!(d.mount(SlotId::initial(slot), None, LayoutKind::Image, &style, "", None).unwrap());
            }
            while !d.commit() {}
            run(1000, |i| {
                d.begin();
                for slot in 1..=32 {
                    d.set_image_intrinsic(SlotId::initial(slot),
                        Some((black_box(i+1) as f32, slot as f32))).unwrap();
                }
                let n = d.releafed.len();
                if i % 2 == 0 {
                    while d.rollback().is_none() {}
                } else {
                    while !d.commit() {}
                }
                n
            })
        }
        "lines" => {
            let mut session = inline::line_driver();
            run(200_000, |i| {
                let op = match i % 32 {
                    31 => 3,
                    15 => 4,
                    2 | 8 => 2,
                    5..=7 => 0,
                    _ => 1,
                };
                session(op, true, (i % 127) as u32, 1, i as u32) as usize
            })
        }
        "undo" => run(2000, |_| {
            let mut log = UndoLog::default();
            for i in 0..129 {
                log.push(DriverUndo::RootAdded(SlotId::initial(black_box(i))));
            }
            let mut total = 0;
            while let Some(item) = log.pop() {
                let DriverUndo::RootAdded(s) = black_box(item) else {
                    unreachable!()
                };
                total += s.slot as usize;
            }
            log.settle();
            total
        }),
        "grid" => run(400, |_| {
            let mut pending = None;
            loop {
                match TextEdit::poll(
                    &mut pending,
                    "test",
                    id,
                    black_box(text.as_str()),
                    None,
                    true,
                )
                .unwrap()
                {
                    Poll::Ready(Some(s)) => break black_box(s).len(),
                    Poll::Pending => (),
                    _ => unreachable!(),
                }
            }
        }),
        "interior" => {
            let mut geometry = Geometry::default();
            geometry.scroll = Some(Box::new(ScrollGeometry {
                port: Default::default(),
                overflow: Default::default(),
            }));
            run(200000, |i| {
                geometry.padding.bottom = LayoutUnit::from_raw(i as i32);
                let Some(LayoutInterior::Scroll(bounds)) =
                    black_box(modal::interior_sample(black_box(&geometry)))
                else {
                    unreachable!()
                };
                bounds.padding[2] as usize
            });
        }
        "rollback" => {
            let mut d = inspectable_driver();
            run(1000, |_| {
                d.begin();
                assert!(d
                    .mount(
                        id,
                        None,
                        LayoutKind::Text,
                        &style,
                        black_box("example"),
                        None
                    )
                    .unwrap());
                d.set_leaf_reservation(id, Some("caption")).unwrap();
                loop {
                    if let Some(done) = d.rollback() {
                        break done as usize;
                    }
                }
            });
        }
        "insert128" | "insert2048" | "insert8192" => {
            // Mount outside timing. Every measured turn starts with
            // an empty store, inserts N captions and rolls back to it.
            let n = name[6..].parse::<u32>().unwrap();
            let ids = (1..=n).map(SlotId::initial).collect::<Vec<_>>();
            let mut d = inspectable_driver();
            d.begin();
            for &key in &ids {
                assert!(d
                    .mount(key, None, LayoutKind::Text, &style, "", None)
                    .unwrap());
                d.nodes.find_mut(&slot_key(key)).unwrap().is_caption = true;
            }
            while !d.commit() {}
            run((81920 / n) as usize, |i| {
                d.begin();
                let mut total = 0;
                for &key in &ids {
                    let value = if (i + key.slot as usize) % 2 == 0 {
                        "left"
                    } else {
                        "right"
                    };
                    d.set_leaf_reservation(key, Some(black_box(value))).unwrap();
                    total += black_box(d.reservations.get(&key).unwrap()).len();
                }
                while d.rollback().is_none() {}
                assert!(d.reservations.get(&id).is_none());
                total
            });
        }
        "select" | "reserve" => {
            let mut d = inspectable_driver();
            d.begin();
            let ids = (2..6).map(SlotId::initial).collect::<Vec<_>>();
            for key in [id].into_iter().chain(ids.iter().copied()) {
                assert!(d
                    .mount(key, None, LayoutKind::Text, &style, "value", None)
                    .unwrap());
            }
            d.native_button_sizing = true;
            d.nodes.find_mut(&slot_key(id)).unwrap().captions = Some(Rc::new(ids.clone()));
            for key in &ids {
                d.set_leaf_reservation(*key, Some("other")).unwrap();
            }
            if name == "select" {
                run(20000, |_| {
                    let s = leaf::labels(&d, black_box(id));
                    black_box(s).len()
                });
            } else {
                d.nodes.find_mut(&slot_key(id)).unwrap().is_caption = true;
                run(20000, |i| {
                    let v = if i % 2 == 0 { "left" } else { "right" };
                    d.set_leaf_reservation(id, Some(black_box(v))).unwrap();
                    black_box(d.reservations.get(&id).unwrap()).len()
                });
                d.nodes.find_mut(&slot_key(id)).unwrap().is_caption = false;
            }
            d.nodes.find_mut(&slot_key(id)).unwrap().captions = None;
            while d.rollback().is_none() {}
        }
        _ => unreachable!(),
    }
}
