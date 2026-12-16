#[derive(Clone,Default)]
pub(super) struct Graph(Vec<u8>);

struct Inputs(Vec<u8>);
impl Inputs {
    fn values(&self)->impl Iterator<Item=&Path> {
        let mut bytes=self.0.as_slice();
        std::iter::from_fn(move||{
            if bytes.is_empty(){return None}
            Some(next_path(&mut bytes))
        })
    }
}

fn next_path<'a>(s:&mut &'a [u8])->&'a Path{
    use std::os::unix::ffi::OsStrExt;
    Path::new(std::ffi::OsStr::from_bytes(super::bridge::take(s)))
}
fn graph_step(mode:u8,input:&[u8])->Vec<u8>{
    super::bridge::validated(|dst|super::bridge::ffi::at_packages_sdk_store(mode,input,dst))
}
fn swiftpm(mode:u8,input:&[u8])->Vec<u8>{
    super::bridge::validated(|dst|super::bridge::ffi::at_packages_swiftpm(mode,input,dst))
}
fn sdk_path(mode:u8,parent:&Path)->PathBuf{
    use std::os::unix::ffi::OsStringExt;
    PathBuf::from(std::ffi::OsString::from_vec(swiftpm(mode,parent.as_os_str().as_encoded_bytes())))
}
impl Graph{
    pub(super) fn bytes(&self)->&[u8]{&self.0}
    fn insert(&mut self,kind:u8,path:&Path)->Result<(),String>{
        let path=path.as_os_str().as_encoded_bytes();
        let mut input=u32::try_from(path.len()).unwrap().to_le_bytes().to_vec();
        input.extend(path);
        input.extend_from_slice(&self.0);
        let data=graph_step(kind,&input);
        if data[0]!=0{return Err(std::str::from_utf8(&data[1..]).unwrap().to_owned());}
        self.0=data[1..].to_owned();
        Ok(())
    }
    fn input(&self,kind:u8)->Inputs{Inputs(graph_step(kind,&self.0))}
}
