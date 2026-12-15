pub(super) fn registry(entries:&[Operation],commands:&str,separate:bool,out:&mut String){
    use super::bridge;
    let s=bridge::operations(entries,commands);
    out.push_str(&bridge::text(|dst|bridge::ffi::at_packages_registry(separate.into(),&s,dst)));
}
