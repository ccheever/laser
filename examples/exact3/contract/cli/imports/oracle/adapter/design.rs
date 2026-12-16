pub(super) fn package_design(
    policy:Option<&mut crate::workspace_policy::ActivePolicy>,root:&Path,manifest:&Path
)->Option<crate::resolve::PackageDesign>{
    use std::os::unix::ffi::OsStrExt;
    let text=crate::workspace_policy::read_for_diagnostics(policy,manifest)?;
    let root=root.as_os_str().as_bytes();
    let mut nodes=vec![0;7*text.len()];
    let [mut buf,mut tmp,mut aux,mut dst]=std::array::from_fn(|_|vec![0;text.len()+root.len()+128]);
    let mut meta=[0;3];
    let n=cli_k::manifest::cli_inspect_manifest(3,text.as_bytes(),b"",root,&mut nodes,
        &mut buf,&mut tmp,&mut aux,&mut dst,&mut meta).unwrap();
    assert_ne!(n,-1,"manifest output capacity");
    if n<0 {return None}
    Some(crate::resolve::PackageDesign {
        path:std::ffi::OsStr::from_bytes(&dst[..n as usize]).into(),
        name:std::str::from_utf8(&aux[..meta[0] as usize]).unwrap().into(),
        named:meta[1]!=0,
    })
}
