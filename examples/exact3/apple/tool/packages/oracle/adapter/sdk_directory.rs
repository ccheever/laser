    use std::os::unix::ffi::{OsStrExt,OsStringExt};
    let bytes=super::bridge::write(|dst|
        super::bridge::ffi::at_packages_sdk_directory(out.as_os_str().as_bytes(),name.as_bytes(),dst));
    let dir=PathBuf::from(std::ffi::OsString::from_vec(bytes));
