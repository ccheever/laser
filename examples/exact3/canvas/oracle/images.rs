// A stream of host completions, draws, releases and observations.
fn image_traces() {
    use exact_canvas::{ImageTable, Images};
    let mut seed = 55u32;
    for i in 0..32 {
        let images = ImageTable::default();
        let mut events = vec![];
        let mut results = vec![];
        for k in 0..40 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let code = if i == 0 {
                [0, 0, 1, 2, 3, 0, 6, 0, 4, 5, 1, 2, 3, 5][k % 14]
            } else {
                ((seed >> 20) % 7) as u8
            };
            let src = if i == 0 {
                "a"
            } else {
                ["a", "b", "π", "x:y", ""][seed as usize % 5]
            };
            let id = if i == 0 {
                9
            } else {
                u64::MAX - ((seed >> 8) % 4) as u64
            };
            let mut op = vec![code];
            blob(&mut op, src.as_bytes());
            let mut reply = vec![];
            match code {
                0 => {
                    op.extend(id.to_le_bytes());
                    if let Some((w, h)) = images.size(id, src) {
                        reply.extend(w.to_le_bytes());
                        reply.extend(h.to_le_bytes())
                    }
                }
                1 => {
                    for s in images.take_requests() {
                        blob(&mut reply, s.as_bytes())
                    }
                }
                2 => reply.push(images.pending() as u8),
                3 | 4 => {
                    let answer = if code == 3 {
                        let w = if seed % 3 == 0 { 0 } else { 5 };
                        op.extend(u32::to_le_bytes(w));
                        op.extend(4u32.to_le_bytes());
                        Ok((w, 4))
                    } else {
                        blob(&mut op, "bad π".as_bytes());
                        Err("bad π".to_owned())
                    };
                    let also = [id, 9, id];
                    for v in also {
                        op.extend(v.to_le_bytes())
                    }
                    for v in images.answer(src, answer, &also) {
                        reply.extend(v.to_le_bytes());
                    }
                }
                5 => {
                    op.extend(id.to_le_bytes());
                    for s in images.broken(id) {
                        blob(&mut reply, s.as_bytes())
                    }
                }
                6 => images.release(src),
                _ => unreachable!(),
            }
            blob(&mut events, &op);
            blob(&mut results, &reply);
        }
        emit("images", &events, &results);
    }
}
