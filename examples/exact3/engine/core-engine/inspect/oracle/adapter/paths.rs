#[derive(Default)]
struct InspectPaths {
    store:k::CeInspectFiles,
    data:Vec<u8>,
    ends:Vec<u32>,
}
impl InspectPaths {
    fn put(&mut self,path:&Path)->usize {
        use std::os::unix::ffi::OsStrExt;
        let bytes=path.as_os_str().as_bytes();
        loop {
            let at=k::ce_inspect_file_add(&mut self.store,&mut self.data,&mut self.ends,bytes).unwrap();
            if at!= -1 {return at.try_into().unwrap()}
            if self.ends.len()==self.store.count as usize {self.ends.resize((self.ends.len()*2).max(4),0)}
            let need=self.store.used as usize+bytes.len();
            if need>self.data.len(){self.data.resize((self.data.len()*2).max(need),0)}
        }
    }
    fn get(&self,at:usize)->Option<&Path>{
        use std::os::unix::ffi::OsStrExt;
        let span=k::ce_inspect_file_get(self.store,&self.ends,at as u64).unwrap();
        if span.first==u32::MAX {return None}
        let start=span.first as usize;
        Some(Path::new(std::ffi::OsStr::from_bytes(&self.data[start..start+span.count as usize])))
    }
    fn iter(&self)->impl Iterator<Item=&Path> {
        (0..self.store.count).map(|i|self.get(i as usize).unwrap())
    }
}
