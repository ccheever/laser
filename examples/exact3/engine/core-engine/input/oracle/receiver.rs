// Exercise the private receiver's original map type and two source methods.
// Acquisition models the entry(...).or_insert_with(...) in field_observation.
#[path = "abi/input.rs"]
#[allow(dead_code)]
mod k;
#[path = "abi/holds.rs"]
#[allow(dead_code)]
mod holds;
include!("receiver_methods.rs");

fn verify(stock: &Receiver, rows: &[u32], pool: &[u8]) {
    assert_eq!(rows.len(), 4 * stock.composing.len());
    let mut occupied = 0;
    for ((&node, (generation, interaction, text)), r) in
        stock.composing.iter().zip(rows.chunks_exact(4))
    {
        assert_eq!(&r[..3], &[node, *generation, *interaction]);
        match text {
            None => assert_eq!(r[3], 0),
            Some(s) => {
                let at = r[3] as usize - 1;
                let len = u32::from_le_bytes(pool[at..at + 4].try_into().unwrap()) as usize;
                assert_eq!(&pool[at + 4..at + 4 + len], s.as_bytes());
                occupied += len + 4;
            }
        }
    }
    assert_eq!(occupied, pool.len());
    assert_eq!(
        stock.needs_text_comparison(),
        k::ce_input_needs_text_comparison(stock.held_text, rows.len() as u32 / 4).unwrap()
    );
}

fn main() {
    let mut seed = 0x61d3_b7e9u32;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let mut session = holds::host::Session::new(1).unwrap();
    session.create(0).unwrap();
    let mut stock = Receiver::default();
    let mut pool = Vec::new();
    let mut rows = Vec::new();
    let mut counts = [0; 4];
    for step in 0..1_000_000 {
        let node = if step % 111 == 0 { u32::MAX } else { random() % 32 };
        let found = k::ce_input_lookup(&rows, node).unwrap();
        let held = stock.composing.get(&node);
        assert_eq!(found != 0, held.is_some());
        if found != 0 {
            assert_eq!(rows[found as usize - 1], node);
        }
        let bits = random();
        if bits % 4 == 0 {
            let removed = [node, random() % 32, node];
            let used = k::ce_input_release(&mut rows, &mut pool, &removed).unwrap();
            rows.truncate(used as u32 as usize);
            pool.truncate((used >> 32) as usize);
            assert!(session.release(0, &removed, true).unwrap());
            stock.retire(removed.to_vec());
            counts[0] += 1;
        } else {
            let mut generation = random();
            let mut interaction = random();
            if let Some((g, i, _)) = held {
                if bits & 16 != 0 { generation = *g; }
                if bits & 32 != 0 { interaction = *i; }
            }
            let expected = match held {
                None => 1,
                Some((g, i, _)) if (*g, *i) == (generation, interaction) => 2,
                _ => 3,
            };
            let value = match bits % 7 {
                0 => None,
                1 => Some(String::new()),
                _ => Some(format!("ø\0{step}東京")),
            };
            let bytes = value.as_deref().unwrap_or_default().as_bytes();
            let (n, used) = (rows.len(), pool.len());
            rows.resize(n + 4, 0);
            if value.is_some() {
                pool.resize(used + 4 + bytes.len(), 0);
            }
            let result = k::ce_input_overlay(
                &mut rows, node, generation, interaction, &mut pool,
                used as u32, value.is_some(), bytes,
            ).unwrap();
            assert_eq!(result, expected);
            assert_eq!(session.acquire(0,node,generation,interaction,value.is_some(),bytes).unwrap(),expected);
            counts[result as usize] += 1;
            if result != 1 {
                rows.truncate(n);
                pool.truncate(used);
            }
            stock.composing.entry(node).or_insert((generation, interaction, value));
        }
        verify(&stock, &rows, &pool);
        assert_eq!(session.count(0).unwrap() as usize, stock.composing.len());
        assert_eq!(session.compare_text(0).unwrap(),stock.needs_text_comparison());
        for (index, (&node, (generation, interaction, text))) in stock.composing.iter().enumerate() {
            let at=index as u32;
            assert_eq!(session.identity(0,at).unwrap(),(u64::from(*generation)<<32)|u64::from(node));
            assert_eq!(session.status(0,node,*generation,*interaction).unwrap(),2);
            let size=session.size_at(0,at).unwrap();
            assert_eq!(size,text.as_ref().map_or(0,|s|s.len() as u32+1));
            if let Some(text)=text {
                let mut dst=vec![0;text.len()];
                assert!(session.read_text(0,at,&mut dst).unwrap());
                assert_eq!(dst,text.as_bytes());
            }
        }
    }
    println!("{} {} {} {}", counts[0], counts[1], counts[2], counts[3]);
}
