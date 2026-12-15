pub(super) fn registry(entries:&[u8],commands:&str,separate:bool,out:&mut String){
    use super::bridge;
    let mut s=vec![];
    bridge::field(&mut s,commands);
    s.extend_from_slice(entries);
    out.push_str(&bridge::text(|dst|bridge::ffi::at_packages_registry(separate.into(),&s,dst)));
}
