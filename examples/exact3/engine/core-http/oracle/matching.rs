// Use exactly the ROWS collection and mount used in streaming.rs.
include!(concat!(
    env!("LANE_ROOT"),
    "/rust/engine/core-http/tests/streaming.rs"
));
use super::hex;
fn body(keys: &[u8]) -> String {
    format!(
        "[{}]",
        keys.iter()
            .map(|k| format!(r#"{{"id":{k},"label":"x","count":1}}"#))
            .collect::<Vec<_>>()
            .join(",")
    )
}
pub fn harvest() {
    let names = ["id", "label", "count"];
    let (mut s, p) = mount(ROWS);
    let mut seed = 8991u32;
    let mut old = vec![];
    let mut inputs = vec![
        vec![1, 1, 2, 3, 4, 5],
        vec![1, 3, 4, 5, 2],
        vec![1, 3],
        vec![],
    ];
    for _ in 0..120 {
        let mut random = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed >> 16
        };
        inputs.push((0..random() % 30).map(|_| (random() % 12) as u8).collect())
    }
    for keys in inputs {
        let c = s.collection(p).unwrap();
        let ids: Vec<_> = c.iter().collect();
        let mut slots = Vec::new();
        for v in &ids {
            slots.extend(((u64::from(v.slot) << 32) | u64::from(v.generation)).to_le_bytes())
        }
        let rank = |id| ids.iter().position(|&v| v == id).unwrap() as u8 + 1;
        let raw = body(&keys);
        for budget in if keys == [1, 3, 4, 5, 2] {
            vec![0, 1, 2, 256]
        } else {
            vec![256]
        } {
            let decoder = StreamingJsonDecoder::new(&names, budget);
            let mut edits = vec![];
            let mut input = raw.bytes();
            let status = decoder.ingest(&mut input, c, |e| {
                match e {
                    KeyedEdit::MoveBefore { id, anchor } => {
                        edits.extend([26, rank(id), anchor.map_or(0, rank)])
                    }
                    KeyedEdit::Delete(id) => edits.extend([28, rank(id), 0]),
                    KeyedEdit::Insert { at, fields } => {
                        let Scalar::U32(key) = fields[0] else {
                            panic!()
                        };
                        edits.extend([25, at as u8, key as u8])
                    }
                    _ => panic!(),
                }
                Ok(())
            });
            let code = match status {
                Ok(_) => 1,
                Err(CoreFault::BudgetExceeded) => 3,
                _ => panic!(),
            };
            println!(
                "match {} {} {} {budget} {code} {} {}",
                hex(&old),
                hex(&slots),
                hex(&keys),
                raw.len() - input.len(),
                hex(&edits)
            );
        }
        let receipt = StreamingJsonDecoder::new(&names, 256)
            .decode(raw.as_bytes(), c)
            .unwrap()
            .0;
        s.turn(|t| t.apply_keyed(receipt)).unwrap();
        old = keys;
    }
}
