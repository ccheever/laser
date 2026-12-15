#[derive(Clone,Default)]
struct Inputs(Vec<u8>);

impl Inputs {
    fn values(&self)->impl Iterator<Item=&Path> {
        use std::os::unix::ffi::OsStrExt;
        let mut bytes=self.0.as_slice();
        std::iter::from_fn(move||{
            if bytes.is_empty() {return None;}
            let n=u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
            let path=Path::new(std::ffi::OsStr::from_bytes(&bytes[4..4+n]));
            bytes=&bytes[4+n..];
            Some(path)
        })
    }
    fn is_empty(&self)->bool{self.0.is_empty()}
}

fn unique(map:&mut Inputs,path:&Path,kind:&str)->Result<(),String>{
    use std::os::unix::ffi::OsStrExt;
    let mut next=vec![0;map.0.len()+4+path.as_os_str().as_bytes().len()];
    let mut offset=[0];
    let n=super::bridge::ffi::at_packages_sdk_select(&map.0,path.as_os_str().as_bytes(),&mut next,&mut offset).unwrap();
    if n==0{return Err("Swift SDK inputs must use UTF-8 names".into());}
    if n == -1{
        let p=offset[0] as usize;
        let size=u32::from_le_bytes(map.0[p..p+4].try_into().unwrap()) as usize;
        let other=Path::new(std::ffi::OsStr::from_bytes(&map.0[p+4..p+4+size]));
        let name=path.file_stem().unwrap().to_str().unwrap();
        return Err(format!("duplicate {kind} {name}: {} and {}",other.display(),path.display()));
    }
    assert_eq!(n,next.len() as i64);
    map.0=next;
    Ok(())
}
