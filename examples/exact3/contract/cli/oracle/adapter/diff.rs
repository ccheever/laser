pub fn unified(path: &str, before: &str, after: &str) -> String {
    let mut words = Vec::new();
    let mut dst = Vec::new();
    let mut need = [0; 2];
    loop {
        let n = cli_k::cli_unified(
            path.as_bytes(),
            before.as_bytes(),
            after.as_bytes(),
            &mut words,
            &mut dst,
            &mut need,
        )
        .expect("K diff trap");
        if n != -1 {
            dst.truncate(usize::try_from(n).expect("K diff rejected input"));
            return String::from_utf8(dst).unwrap();
        }
        assert!(need[0] > words.len() as u64 || need[1] > dst.len() as u64);
        words.resize(need[0] as usize, 0);
        dst.resize(need[1] as usize, 0);
    }
}
