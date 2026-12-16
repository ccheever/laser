fn pair(i: u32, k: bool) -> u64 {
    let (failed, poisoned) = (i & 1 != 0, i & 2 != 0);
    let status = if k {
        ffi::gws_resume(2, failed, poisoned).unwrap()
    } else if !failed { 0 } else if poisoned { 2 } else { 1 };
    status.into()
}
