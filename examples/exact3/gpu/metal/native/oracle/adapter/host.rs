    // Read errno before crossing the ABI. K chooses whether to report it.
    let errno = std::io::Error::last_os_error();
    match gm_host::gm_native_os_build(status != 0, len as u64, &output).unwrap() {
        129 => Err(format!("read OS build for Metal archive: {errno}")),
        0 => Err("invalid OS build for Metal archive".into()),
        n => Ok(output[..n as usize].to_vec()),
    }
}
