#[allow(dead_code)]
mod k {
    include!(env!("EVENTS_ABI"));
}
use std::io::Read;
fn main() {
    let mut bytes = Vec::new();
    std::fs::File::open("trace.bin")
        .unwrap()
        .read_to_end(&mut bytes)
        .unwrap();
    let mut data = &bytes[..];
    let mut count = 0;
    while !data.is_empty() {
        let [tick, fold, fault, queued, cleared, taken, src_len, dst_len]: [u64; 8] =
            std::array::from_fn(|i| u64::from_le_bytes(data[i * 8..][..8].try_into().unwrap()));
        let (src, tail) = data[64..].split_at(src_len as usize);
        let (dst, tail) = tail.split_at(dst_len as usize);
        data = tail;
        let mut buf = vec![0; src.len() * 4 + 64];
        let mut rows = vec![0; src.len() * 2 + 16];
        let mut order = vec![0; src.len() / 6 + 2];
        let result = k::gc_input_admit(
            src,
            tick,
            fold != 0,
            fault.try_into().unwrap(),
            queued.try_into().unwrap(),
            cleared,
            &mut rows,
            &mut order,
            &mut buf,
        )
        .unwrap();
        if result.status != 0
            || result.arguments as u64 != taken
            || &buf[..result.length as usize] != dst
        {
            let at = buf
                .iter()
                .zip(dst)
                .position(|(a, b)| a != b)
                .unwrap_or(dst.len());
            panic!("trace {count} tick={tick} fold={fold} fault={fault} {result:?} offset={at} expected={:?} received={:?}", &dst[at..dst.len().min(at+30)], &buf[at..buf.len().min(at+30)]);
        }
        count += 1;
    }
    println!("matched {count} Rust admissions");
    // Rust's holding, contact cancellations and held-move digest for each
    // generated input (oracle/generated_admissions.rs).
    let bytes = std::fs::read("snapshots.bin").unwrap();
    let mut data = &bytes[..];
    let mut snapshots = 0;
    while !data.is_empty() {
        let tick = u64::from_le_bytes(data[..8].try_into().unwrap());
        let (omit, slots) = (data[8] != 0, data[9] != 0);
        data = &data[10..];
        let mut blob = || {
            let n = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
            let b = &data[4..4 + n];
            data = &data[4 + n..];
            b
        };
        let (frame, holding, cancel, cancels, moves) = (blob(), blob(), blob(), blob(), blob());
        let digest = u64::from_le_bytes(data[..8].try_into().unwrap());
        data = &data[8..];
        let mut rows = vec![0; frame.len() * 2 + 16];
        let mut dst = vec![0; frame.len() * 7 + 16];
        let n = k::gc_sim_holding(frame, tick, &mut rows, &mut dst).unwrap();
        assert_eq!(&dst[..n as usize], holding, "holding {snapshots}");
        if slots {
            let mut rows = vec![0; cancel.len() * 2 + 16];
            let mut dst = vec![0; cancel.len() * 2 + 16];
            let n = k::gc_sim_contact_cancellations(cancel, tick, &mut rows, &mut dst).unwrap();
            assert_eq!(&dst[..n as usize], cancels, "cancellations {snapshots}");
        }
        let mut indices = vec![0; moves.len() / 13 + 1];
        let mut dst = vec![0; moves.len() + 26];
        let n = k::gc_events_hash_moves(moves, omit, &mut indices, &mut dst).unwrap();
        let mut h = exact_game_core::data::Hasher::new();
        h.raw(&dst[..n as usize]);
        assert_eq!(h.finish(), digest, "digest {snapshots}");
        snapshots += 1;
    }
    println!("matched {snapshots} Rust snapshots");
}
