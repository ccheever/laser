// Model the four newly ported operations over decoded plan facts. Keep
// the expected sets and the scheduling order independent of K's layout.
use std::collections::BTreeSet;
include!(env!("ABI"));

fn main() {
    let mut state = 0x7a8d_6873u32;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    let mut trials = 0;
    let mut steps = 0;
    for i in 0..1_000_000 {
        let width = next() % 17;
        let mut selected = [0; 16];
        let mut reached = vec![];
        for j in 0..width {
            selected[j as usize] = (next() & 1) as u8;
            if selected[j as usize] != 0 || next() & 1 == 0 {
                reached.push(j);
            }
        }
        let reads = (0..next() % 23).map(|_| next() % 20).collect::<Vec<_>>();
        let expected = reads
            .iter()
            .filter(|&&id| id < width && selected[id as usize] != 0)
            .map(|id| reached.binary_search(id).unwrap() as u32)
            .collect::<BTreeSet<_>>();
        let mut output = [u32::MAX; 24];
        let len =
            web_derives_leaf_reads(&selected[..width as usize], &reads, &reached, &mut output)
                .unwrap();
        assert_eq!(
            len,
            expected.len() as i64,
            "{i} {reads:?} {selected:?} {reached:?}"
        );
        assert!(
            expected
                .into_iter()
                .eq(output[..len as usize].iter().copied()),
            "{i} {reads:?} {selected:?} {reached:?}"
        );

        let mut actions = vec![];
        let mut writes = vec![];
        for id in 0..4 {
            let params = 16 + 4 * id;
            let count = next() % 5;
            actions.extend([params, params + next() % 5, writes.len() as u32, count]);
            writes.extend((0..count).map(|_| next() % 16));
        }
        let handlers = (0..next() % 10).map(|_| next() % 4).collect::<Vec<_>>();
        let mut want = [0; 32];
        for &id in &handlers {
            let row = &actions[4 * id as usize..];
            for j in row[0]..row[1] {
                want[j as usize] = 1;
            }
            for j in row[2]..row[2] + row[3] {
                want[writes[j as usize] as usize] = 1;
            }
        }
        let mut mask = [255; 32];
        let n = web_derives_seeds(&handlers, &actions, &writes, &mut mask).unwrap();
        assert_eq!(mask, want, "{i} {handlers:?} {actions:?} {writes:?}");
        assert_eq!(n, want.iter().map(|&v| v as i64).sum::<i64>(), "trial {i}");

        let mut sinks = vec![];
        let mut want = BTreeSet::new();
        for _ in 0..next() % 25 {
            let tag = next() % 4;
            let key = [
                tag,
                next() % 4,
                if tag == 1 { 0 } else { next() % 3 },
                if tag == 2 { next() } else { 0 },
            ];
            let vertex = next() % 32;
            sinks.extend(key);
            sinks.push(vertex);
            if mask[vertex as usize] != 0 {
                want.insert(key);
            }
        }
        let n = web_derives_sinks(&sinks, &mask, &mut output).unwrap();
        assert_eq!(n, want.len() as i64, "{i} {mask:?} {sinks:?}");
        for (rank, key) in want.iter().enumerate() {
            let row = &sinks[output[rank] as usize * 5..];
            assert_eq!(&row[..4], key, "{i} {mask:?} {sinks:?}");
            assert_ne!(mask[row[4] as usize], 0, "{i} {mask:?} {sinks:?}");
        }

        // Interleave schedule and pop. Sixteen distinct pairs fit the
        // table. A one-element stack initially forces retries on demand.
        let mut store = vec![0; 3 + 3 * 17 + 2];
        let mut stack = vec![];
        let mut seen = BTreeSet::new();
        let mut ops = vec![];
        for step in 0..24 {
            if step < 16 && next() % 3 != 0 {
                let pair = (next() % 4, next() % 4);
                ops.push(Some(pair));
                stack.push(pair);
                let mut result = web_derives_pending(0, 17, pair.0, pair.1, &mut store).unwrap();
                if result == -1 {
                    store.resize(store.len() + 4, 0);
                    result = web_derives_pending(0, 17, pair.0, pair.1, &mut store).unwrap();
                }
                assert_eq!(result, 0, "{i} {ops:?}");
            } else {
                ops.push(None);
                let expected = std::iter::from_fn(|| stack.pop()).find(|&x| seen.insert(x));
                let n = web_derives_pending(1, 17, 0, 0, &mut store).unwrap();
                assert_eq!(n, expected.is_some() as i32, "{i} {ops:?}");
                if let Some(x) = expected {
                    assert_eq!((store[1], store[2]), x, "{i} {ops:?}");
                }
            }
            steps += 1;
        }
        trials += 1;
    }
    println!("{trials} {steps}");
}
