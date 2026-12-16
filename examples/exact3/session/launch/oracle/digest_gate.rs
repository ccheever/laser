// The same digest function used in the installed adapter, including the
// chunk boundary. Observe both calls before allowing a stock substitution.
mod reference {
    use std::path::Path;
    include!("private_bodies.rs");
}
mod adapter {
    use super::k;
    include!("installed_digest.rs");
}
mod k {
    use std::cell::Cell;
    mod abi {
        include!("session.rs");
    }
    thread_local! {
        pub static MODE: Cell<u8> = const { Cell::new(0) };
        pub static START: Cell<usize> = const { Cell::new(0) };
        pub static EXTEND: Cell<usize> = const { Cell::new(0) };
    }
    pub fn ses_launch_digest(seed: u64, bytes: &[u8]) -> Result<u64, abi::LaserError> {
        assert!(bytes.len() <= 65536);
        START.set(START.get() + 1);
        let h = abi::ses_launch_digest(seed, bytes)?;
        Ok(h ^ u64::from(MODE.get() == 1))
    }
    pub fn ses_launch_extend(seed: u64, bytes: &[u8]) -> Result<u64, abi::LaserError> {
        assert!(bytes.len() <= 65536);
        EXTEND.set(EXTEND.get() + 1);
        let h = abi::ses_launch_extend(seed, bytes)?;
        Ok(h ^ u64::from(MODE.get() == 2))
    }
}

fn main() {
    let data: Vec<_> = (0..1_048_576).map(|n| (n * 91 + 19) as u8).collect();
    let mut count = 0;
    for size in [0, 1, 65535, 65536, 65537, 131072, 131073, data.len()] {
        for seed in [0, 1, u64::MAX] {
            let input = &data[..size];
            let start = k::START.get();
            let extend = k::EXTEND.get();
            assert_eq!(adapter::digest(seed, input), reference::digest(seed, input));
            assert_eq!(k::START.get() - start, 1);
            assert_eq!(k::EXTEND.get() - extend, size.saturating_sub(1) / 65536);
            count += 1;
        }
    }
    // Seed 7 XOR first byte 7 is zero. The rest of this chunk keeps
    // zero until the next loan, where starting a new hash would be wrong.
    let mut zero = [0u8; 65537];
    zero[0] = 7;
    zero[65536] = 13;
    assert_eq!(reference::digest(7, &zero[..65536]), 0);
    let expected = reference::digest(7, &zero);
    assert_eq!(adapter::digest(7, &zero), expected);
    let mut refused = 0;
    for challenge in [1, 2] {
        k::MODE.set(challenge);
        let challenged = adapter::digest(7, &zero);
        assert_ne!(challenged, expected);
        for skip in [true, false] {
            let before = (k::START.get(), k::EXTEND.get());
            if !skip {
                std::hint::black_box(adapter::digest(7, &zero));
            }
            let bypass = reference::digest(7, &zero);
            let calls = usize::from(!skip);
            assert_eq!(k::START.get() - before.0, calls);
            assert_eq!(k::EXTEND.get() - before.1, calls);
            assert_ne!(bypass, challenged);
            refused += 1;
        }
    }
    println!("{} {refused}", count + 1);
}
