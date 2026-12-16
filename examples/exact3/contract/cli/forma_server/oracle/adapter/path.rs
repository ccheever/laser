fn extension_bytes(path: &Path) -> &[u8] {
    let raw = path.as_os_str().as_encoded_bytes();
    &raw[..crate::fs_ffi::cli_fs_leaf(raw).unwrap() as usize]
}

fn ordered_path(path: &Path) -> Vec<u8> {
    let raw = path.as_os_str().as_encoded_bytes();
    let mut key = vec![0;raw.len().saturating_add(8).min(u32::MAX as usize)];
    loop {
        let n = crate::fs_ffi::cli_fs_path_key(raw,&mut key).unwrap();
        if n>=0 { key.truncate(n as usize); return key; }
        assert!(n== -1 && key.len()<u32::MAX as usize);
        key.resize(key.len().saturating_mul(2).min(u32::MAX as usize),0);
    }
}
