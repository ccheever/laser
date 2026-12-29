pub fn sieve(bits: &mut [u64], limit: u32) -> u32 {
    let limit = limit as usize;
    assert!(limit <= bits.len() * 64);
    bits.fill(0); // a bit is set if its number is no prime
    let mut count = 0;
    for n in 2..limit {
        if bits[n / 64] >> (n % 64) & 1 == 1 {
            continue;
        }
        count += 1;
        let mut m = n * n;
        while m < limit {
            bits[m / 64] |= 1 << (m % 64);
            m += n;
        }
    }
    count
}
