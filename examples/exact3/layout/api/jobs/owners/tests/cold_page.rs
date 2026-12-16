include!(env!("JOB_BINDING"));

fn compare<const N: usize>(mut count: usize, mut seed: u64) {
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    while count != 0 {
        let mut page = host::Session::new(1).unwrap();
        page.create(0).unwrap();
        let mut original: Vec<[u64; N]> = Vec::new();
        let size = count.min(4096);
        count -= size;
        for _ in 0..size {
            let row = std::array::from_fn(|_| next());
            original.push(row);
            assert_eq!(page.la_jobs_cold_append(0, &row).unwrap() as usize, original.len());
        }
        let keep = next() as usize % (size + 1);
        original.truncate(keep);
        assert_eq!(page.la_jobs_cold_cut(0, keep as u32).unwrap(), 1);
        for _ in keep..size {
            let row = std::array::from_fn(|_| next());
            original.push(row);
            assert_eq!(page.la_jobs_cold_append(0, &row).unwrap() as usize, original.len());
        }
        let mut output = [0; N];
        for expected in original.drain(..) {
            assert_eq!(page.la_jobs_cold_next(0, &mut output).unwrap(), 1);
            assert_eq!(expected, output);
        }
        assert_eq!(page.la_jobs_cold_next(0, &mut output).unwrap(), 0);
    }
}

fn main() {
    let count = std::env::args().nth(1).unwrap().parse().unwrap();
    compare::<3>(count, 0x4e50_3162_a08f_5a9d);
    compare::<8>(count, 0xd562_fe13_94f1_0bd7);
    println!("{count}");
}
