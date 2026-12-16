mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let mut seed = 0x5c31f234u32;
    let mut st = [0];
    let mut data = vec![];
    let mut draft = vec![];
    let (mut duplicate, mut closes, mut growths) = (0, 0, 0);
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let size = (seed % 13) as usize;
        let retired = ((seed >> 10) as usize) % (size + 1);
        let kept = size - retired;
        draft.clear();
        for j in 0..size {
            draft.extend([seed.wrapping_add(j as u32), seed ^ ((j as u32) << 16)]);
        }
        let repeated = kept > 1 && seed % 7 == 1;
        if repeated {
            draft[2 * (kept - 1)] = draft[0];
        }
        let before = (st, data.clone());
        let mut reply =
            k::ah_modal_publish(&mut st, &mut data, &draft, (2 * retired) as u32).unwrap();
        if 2 * kept > data.len() {
            assert_eq!(reply, (2 * kept as u64) << 32);
            assert_eq!(st, before.0);
            assert_eq!(data, before.1);
            data.resize(2 * kept, 0);
            growths += 1;
            reply = k::ah_modal_publish(&mut st, &mut data, &draft, (2 * retired) as u32).unwrap();
        }
        if repeated {
            assert_eq!(reply, u64::MAX);
            assert_eq!(st, before.0);
            assert_eq!(data[..before.1.len()], before.1);
            duplicate += 1;
        } else {
            assert_eq!(reply, 2 * kept as u64);
            let n = k::ah_modal_view(st[0], data.len() as u32).unwrap() as usize;
            assert_eq!(n, 2 * kept);
            assert_eq!(&data[..n], &draft[..n]);
            if retired > 0 {
                closes += 1
            }
        }
    }
    println!("1000000 {duplicate} {closes} {growths}");
}
