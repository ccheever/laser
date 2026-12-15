pub fn string(s: &str) -> String {
    let mut dst = vec![0; s.len() + 2];
    loop {
        let n = cli_k::cli_string(s.as_bytes(), &mut dst).unwrap();
        if n == -1 {
            dst.resize(dst.len() * 2, 0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        return String::from_utf8(dst).unwrap();
    }
}

fn quoted_after(text: &str, prefix: &str) -> Vec<String> {
    let mut ranges = vec![0; 2 * (text.len() + 1)];
    let n = cli_k::cli_quoted_after(text.as_bytes(), prefix.as_bytes(), &mut ranges).unwrap();
    ranges[..usize::try_from(n).unwrap()]
        .chunks_exact(2)
        .map(|w| text[w[0] as usize..w[1] as usize].to_owned())
        .collect()
}
