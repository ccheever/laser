pub fn address(path: &str, key: &str) -> String {
    let mut out = vec![0; crate::extent(key.len(), 1, crate::extent(path.len(), 1, 12).expect("address path exceeds K capacity")).expect("address exceeds K capacity") as usize];
    let n = regions_k::ffi::cr_address(path.as_bytes(), key.as_bytes(), &mut out).unwrap();
    assert!(n <= out.len() as u64);
    out.truncate(n as usize);
    String::from_utf8(out).unwrap()
}

pub fn occurrences(address: &str) -> impl Iterator<Item = &str> {
    let mut pos = 0;
    core::iter::from_fn(move || {
        let span = regions_k::ffi::cr_next(address.as_bytes(), pos).unwrap();
        if span == 0 {
            return None;
        }
        pos = u32::try_from(span & 0xffff_ffff).unwrap();
        Some(&address[(span >> 32) as usize..pos as usize])
    })
}

fn push_decimal(out: &mut String, n: usize) {
    let mut buf = [0; 20];
    let len = regions_k::ffi::cr_decimal(n as u64, &mut buf).unwrap();
    out.push_str(core::str::from_utf8(&buf[..len as usize]).unwrap());
}
