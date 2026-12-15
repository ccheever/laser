fn names(text: &str) -> Vec<String> {
    let mut spans = vec![0u64; text.len()];
    let n = crate::dt_ffi::dt_gen_names(text.as_bytes(), &mut spans).unwrap();
    spans[..n as usize].iter().map(|&v| {
        let start = (v >> 32) as usize;
        text[start..start + v as u32 as usize].to_owned()
    }).collect()
}
