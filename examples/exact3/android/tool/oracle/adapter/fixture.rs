use crate::ffi;
pub(crate) const DAY: u64 = 86_400;
pub(crate) fn key() -> [u8; 64] {
    let mut pair = [0; 64];
    assert!(ffi::at_test_key(&mut pair).unwrap());
    pair
}

pub(crate) fn signed_root(key: &[u8; 64], issued_at: u64) -> String {
    let mut dst = [0; 1024];
    let n = ffi::at_signed_root(key, issued_at, &mut dst).unwrap();
    String::from_utf8(dst[..usize::try_from(n).unwrap()].to_vec()).unwrap()
}

pub(crate) fn app_with(root_text: &str) -> tempfile::TempDir {
    let mut dst = vec![0; (root_text.len() * 6 + 512).min(u32::MAX as usize)];
    let mut temp = None;
    let mut n = 0;
    let mut request = ffi::at_fixture_step(0, true).unwrap();
    loop {
        match request {
            0 => return temp.unwrap(),
            1 => temp = Some(tempfile::tempdir().unwrap()),
            2 => {
                n = usize::try_from(ffi::at_bootstrap_json(root_text.as_bytes(), &mut dst).unwrap())
                    .unwrap()
            }
            3 => std::fs::write(
                temp.as_ref().unwrap().path().join("delivery.json"),
                &dst[..n],
            )
            .unwrap(),
            _ => unreachable!(),
        }
        request = ffi::at_fixture_step(request, true).unwrap();
    }
}
pub(crate) fn now() -> u64 {
    assert_eq!(ffi::at_fixture_step(4, true).unwrap(), 5);
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}
