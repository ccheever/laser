#[allow(dead_code)]
mod lists {
    include!(concat!(env!("LISTS_ARCHIVE"), "/abi/lists.rs"));
}

// The scratch test forwards only source windows. Size the staging
// buffer through K, preserving an empty success and a missing anchor.
fn lists_patch(text: &str, anchor: &str, replacement: &str, every: bool) -> String {
    let call = |dst: &mut [u8]| {
        lists::at_lists_replace(text.as_bytes(), anchor.as_bytes(), replacement.as_bytes(), every, dst)
            .expect("K source replacement")
    };
    let n = call(&mut []);
    assert_ne!(n, -1, "missing Swift seed anchor {anchor}");
    let size = if n == 0 { 0 } else { usize::try_from(-n - 2).unwrap() };
    let mut bytes = vec![0; size];
    assert_eq!(call(&mut bytes), size as i64);
    println!("K_PATCH {}", bytes.len());
    String::from_utf8(bytes).unwrap()
}
