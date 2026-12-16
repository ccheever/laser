// Compare the owner with a LIFO stack of the exact ABI inputs.
include!(env!("JOB_BINDING"));
fn main() {
    let count: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut page = host::Session::new(1).unwrap();
    page.create(0).unwrap();
    let mut stack = Vec::new();
    let mut seed = 0xd622_53bd_d74d_0289u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut base = 0;
    let mut got = [0; 15];
    let mut state = [0; 11];
    for i in 0..count {
        if stack.is_empty() { base = next() & !4095; }
        let token = base + stack.len() as u64 + 1;
        let mut row = std::array::from_fn(|_| next());
        for j in [1, 3, 4, 7, 10, 12] { row[j] &= u32::MAX as u64; }
        row[2] = token;
        let step = std::array::from_fn(|_| next());
        assert_eq!(page.la_jobs_save_frame(0, &row).unwrap(), 1);
        assert_eq!(page.la_jobs_save_step(0, token, &step).unwrap(), 1);
        stack.push((row, step));
        assert_eq!(page.la_jobs_read_frame(0, token, false, &mut got, &mut state).unwrap(), 1);
        assert_eq!((got, state), (row, step));
        let drain = stack.len() == 4096 || i + 1 == count;
        while !stack.is_empty() && (drain || (i >= 4096 && next() & 1 == 0)) {
            let (saved, step) = stack.pop().unwrap();
            assert_eq!(page.la_jobs_read_frame(0, saved[2], true, &mut got, &mut state).unwrap(), 1);
            assert_eq!((got, state), (saved, step));
        }
    }
    assert!(stack.is_empty());
    println!("{count}");
}
