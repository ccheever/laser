mod ffi {
    use std::cell::Cell;
    thread_local! { static READINGS: Cell<[u64; 4]> = const { Cell::new([0;4]) }; }
    pub fn set(a: [u64; 4]) {
        READINGS.set(a)
    }
    pub fn thread_cpu_ns() -> u64 {
        let [a, b, c, d] = READINGS.get();
        set([b, c, d, 0]);
        a
    }
}
