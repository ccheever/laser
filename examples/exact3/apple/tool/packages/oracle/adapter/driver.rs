fn driver(out:&Path,mode:u8,help:&str,args:&[String])->Vec<String>{
    super::bridge::strings(&driver_bytes(out,mode,help,args))
}
fn driver_bytes(out:&Path,mode:u8,help:&str,args:&[String])->Vec<u8>{
    use super::bridge;
    let cache=swift_module_cache(out);
    let mut s=vec![];
    for v in [help,&cache.display().to_string(),&out.display().to_string()] {
        bridge::field(&mut s,v);
    }
    for v in args {bridge::field(&mut s,v);}
    bridge::validated(|dst|bridge::ffi::at_packages_driver(mode,&s,dst))
}
fn artifact(out:&Path,mode:u8)->PathBuf {
    use std::os::unix::ffi::{OsStrExt,OsStringExt};
    let bytes=super::bridge::validated(|dst|
        super::bridge::ffi::at_packages_artifact(mode,out.as_os_str().as_bytes(),dst));
    PathBuf::from(std::ffi::OsString::from_vec(bytes))
}
fn probe(mode:u8,path:&str)->Vec<String>{
    super::bridge::strings(&super::bridge::validated(|dst|
        super::bridge::ffi::at_packages_tool_args(mode,path.as_bytes(),dst)))
}
