// Compare the actual generated owner binding to the listener's two Vecs.
// Recreate both listeners repeatedly and alternate calls between their slots.
include!(env!("BINDINGS"));
fn main() {
    let mut seed = 17u64;
    let mut checked = 0;
    let mut history = host::Session::new(2).unwrap();
    for _ in 0..1000 {
        let mut ended = [Vec::new(), Vec::new()];
        let mut pending = [Vec::new(), Vec::new()];
        for slot in 0..2 { history.create(slot).unwrap() }
        for i in 0..1000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let slot = (seed & 1) as u32;
            let gone = &mut ended[slot as usize];
            let queue = &mut pending[slot as usize];
            let ticket = match i % 11 { 0 => 0, 1 => u64::MAX, _ => seed >> 56 };
            match (seed >> 16) % 6 {
                0 => {
                    let input = [ticket, seed, ticket];
                    let src = &input[..(seed as usize >> 8) % 4];
                    assert!(history.cancellations(slot, src).unwrap());
                    gone.extend_from_slice(src);
                    queue.extend_from_slice(src);
                }
                1 => {
                    assert!(history.retire(slot, ticket).unwrap());
                    gone.push(ticket);
                }
                2 => {
                    let mut dst = vec![0; queue.len()];
                    if !queue.is_empty() {
                        let short = dst.len() - 1;
                        assert!(!history.drain(slot, &mut dst[..short]).unwrap());
                        assert!(dst.iter().all(|&n| n == 0));
                    }
                    assert!(history.drain(slot, &mut dst).unwrap());
                    assert_eq!(&dst, queue);
                    queue.clear();
                }
                3 => assert_eq!(history.outstanding(slot, ticket).unwrap(), !gone.contains(&ticket)),
                _ => {
                    let legacy = (seed & 32) != 0;
                    let want = if !legacy { 0 } else {
                        gone.iter().position(|&n| n == ticket).map_or(gone.len() as u64, |i| (1 << 32) + i as u64 + 1)
                    };
                    assert_eq!(history.search(slot, legacy, ticket).unwrap(), want);
                }
            }
            assert_eq!(history.waiting(slot).unwrap() as usize, queue.len());
            if i % 97 == 0 {
                let mut snapshot = vec![0; gone.len()];
                assert_eq!(history.retired(slot, &mut []).unwrap() as usize, gone.len());
                assert_eq!(history.retired(slot, &mut snapshot).unwrap() as usize, gone.len());
                assert_eq!(&snapshot, gone);
            }
            checked += 1;
        }
        for slot in 0..2 { history.destroy(slot).unwrap() }
    }
    println!("{checked}");
}
