include!(concat!(env!("S"), "/abi/gm.rs"));
pub fn main() {
    let data = std::fs::read(concat!(env!("S"), "/vectors")).unwrap();
    let mut s = &data[..];
    let mut count = 0;
    let mut bad = 0;
    while !s.is_empty() {
        let [op, cfg, n, flag, m, k] = std::array::from_fn(|_| {
            let i = u32::from_le_bytes(s[..4].try_into().unwrap());
            s = &s[4..];
            i as usize
        });
        let mut output = vec![0xa5; m + 1024];
        let result = gm_call(op as u32, cfg as u32, &s[..n], &mut output);
        let want = &s[n..n + m];
        let name = String::from_utf8_lossy(&s[n + m..n + m + k]);
        // A one-byte-short output must be retryable. Repeating with the
        // exact size must publish the same bytes as the oversized call.
        let call = |out: &mut [u8]| gm_call(op as u32, cfg as u32, &s[..n], out);
        let mut exact = vec![0; m];
        let loans = m == 0
            || (call(&mut exact[..m - 1]) == Ok(2 << 32)
                && call(&mut exact) == result
                && exact == want);
        if !loans || result != Ok(((flag as u64) << 32) | m as u64) || output[..m] != *want {
            if bad < 15 {
                let len = result.unwrap_or(0) as u32 as usize;
                eprintln!(
                    "mismatch #{count} op={op} cfg={cfg} {name} loans={loans} result={result:?} want={flag}:{m} {:?} got {:?}",
                    String::from_utf8_lossy(&want[..m.min(140)]),
                    String::from_utf8_lossy(&output[..len.min(140)])
                );
            }
            bad += 1;
        }
        s = &s[n + m + k..];
        count += 1;
    }
    println!("{count} native vectors, {bad} mismatches");
    assert_eq!(bad, 0);
}
