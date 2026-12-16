pub fn discover_swift_sources(app_dir:&Path)->Result<Vec<PathBuf>,String>{
    use std::os::unix::ffi::{OsStrExt,OsStringExt};
    let root=bridge::write(|dst|bridge::ffi::at_packages_native(0,app_dir.as_os_str().as_bytes(),dst))?;
    bridge::directory(app_dir,&PathBuf::from(std::ffi::OsString::from_vec(root)),true)
}
