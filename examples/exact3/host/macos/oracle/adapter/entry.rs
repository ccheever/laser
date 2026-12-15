#[allow(unused_imports)]
mod k {
    include!("mac.rs");
}

pub(crate) fn executable(name: &str) -> String {
    let mut result = vec![0; name.len().max(8)];
    let size = k::mac_executable(name.as_bytes(), &mut result).expect("mac_executable trapped");
    let n = usize::try_from(size).unwrap();
    assert!(n <= result.len());
    result.truncate(n);
    String::from_utf8(result).unwrap()
}
