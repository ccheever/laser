// Build with rustc --test so the original logical-read counters stay active.
extern crate alloc;
include!(concat!(env!("RUST_TREE"), "/engine/core-plan/src/lists/index/geometry.rs"));

fn count(out: &mut Vec<u8>, n: usize) {
    out.extend(u32::try_from(n).unwrap().to_le_bytes());
}

#[test]
fn keyed_windows() {
    let keys = ["", "alpha", "é", "a\0b", "🦀", "e\u{301}", "omega", "end"];
    let mut corpus = Vec::new();
    for (n, gap) in [(0, 4.), (1, 0.1), (7, 0.), (7, 4.), (8, 2.5), (8, 0.1), (8, 1e300)] {
        let estimate: f64 = 5. + gap * 2.;
        let mut index = SizeIndex::new(estimate).unwrap();
        index.replace_keys(keys[..n].iter().map(|k| Rc::from(*k)).collect(), None).unwrap();
        index.resize(estimate, gap, &[]).unwrap();

        // Send the key bytes and cumulative ends, never resolved positions.
        let mut block = Vec::new();
        count(&mut block, 0);
        block.extend(estimate.to_bits().to_le_bytes());
        block.extend(gap.to_bits().to_le_bytes());
        count(&mut block, n);
        let mut text = Vec::new();
        for key in &keys[..n] {
            text.extend_from_slice(key.as_bytes());
            count(&mut block, text.len());
        }
        block.extend(text);
        let total = index.total_height();
        let mut calls = 0usize;
        let mut frames = Vec::new();
        for (x, v) in [
            (-0., 0.), (0., estimate), (estimate, 0.), (estimate.next_down(), estimate),
            (estimate.next_up(), 1.), (total.next_down(), 0.), (total, 0.),
            (total.next_up(), 0.), (f64::MAX, 1.), (0., total), (0., f64::MAX),
            (f64::INFINITY, 0.), (0., -1.),
        ] {
            for lead in [[0_f64, 0.], [3., 6.], [f64::NAN, f64::INFINITY]] {
                for pins in [
                    [None, None], [Some(""), None], [None, Some("end")],
                    [Some("missing"), Some("alpha")], [Some("é"), Some("e\u{301}")],
                    [Some("a\0b"), Some("🦀")], [Some("omega"), Some("omega")],
                    [Some("end"), Some("")],
                ] {
                    let visits = index.tree.visits.get();
                    let entries = work::entries();
                    let result = index.window_led(x, v, lead, pins);
                    for value in [x, v, lead[0], lead[1]] {
                        frames.extend(value.to_bits().to_le_bytes());
                    }
                    for key in pins {
                        frames.extend(u64::from(key.is_some()).to_le_bytes());
                    }
                    for key in pins {
                        count(&mut frames, key.unwrap_or_default().len());
                    }
                    for key in pins {
                        frames.extend(key.unwrap_or_default().as_bytes());
                    }
                    frames.extend((index.tree.visits.get() - visits).to_le_bytes());
                    frames.extend((work::entries() - entries).to_le_bytes());
                    match result {
                        Ok(w) => {
                            count(&mut frames, 0);
                            frames.extend(w.offset.to_bits().to_le_bytes());
                            for r in [&w.visible, &w.overscan] {
                                count(&mut frames, r.end);
                                count(&mut frames, r.start);
                            }
                            frames.extend(u64::try_from(w.segments.len()).unwrap().to_le_bytes());
                            for r in w.segments {
                                count(&mut frames, r.end);
                                count(&mut frames, r.start);
                            }
                        }
                        Err(IndexError::InvalidGeometry) => count(&mut frames, 2),
                        other => panic!("unexpected window result {other:?}"),
                    }
                    calls += 1;
                }
            }
        }
        count(&mut block, calls);
        block.extend(frames);
        count(&mut corpus, block.len());
        corpus.extend(block);
    }
    std::fs::write("keyed.bin", corpus).unwrap();
}
