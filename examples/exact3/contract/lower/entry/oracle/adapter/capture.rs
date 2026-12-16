use std::os::unix::ffi::{OsStrExt,OsStringExt};
use std::path::PathBuf;
pub(crate) struct Capture(cl_ffi::capture::host::Session);
impl Default for Capture {
    fn default() -> Self {
        let mut s = cl_ffi::capture::host::Session::new(1).unwrap();
        s.create(0).unwrap();
        Self(s)
    }
}
impl Capture {
    pub fn clear(&mut self) {
        assert_eq!(cl_ffi::cl_entry_capture(&mut self.0,3,&[],false,&mut [],&mut []).unwrap(),6);
    }
    fn append(&mut self, kind: u32, bytes: &[u8], strict: bool) {
        assert_eq!(cl_ffi::cl_entry_capture(&mut self.0,kind,bytes,strict,&mut [],&mut []).unwrap(),0);
    }
    pub fn push(&mut self, path: PathBuf) {
        self.append(0,path.as_os_str().as_bytes(),false);
    }
    fn take(&mut self) -> Option<(Vec<u8>,bool)> {
        let mut info=[0;2];
        let mut dst=Vec::new();
        loop {
            match cl_ffi::cl_entry_capture(&mut self.0,2,&[],false,&mut dst,&mut info).unwrap() {
                1=>return Some((dst,info[1]!=0)),
                2=>dst.resize(info[0] as usize,0),
                3=>return None,
                _=>panic!("invalid capture"),
            }
        }
    }
    pub fn paths(mut self) -> Vec<PathBuf> {
        std::iter::from_fn(||self.take()).map(|(bytes,_)|std::ffi::OsString::from_vec(bytes).into()).collect()
    }
    pub fn candidates(mut self) -> Vec<(String,bool)> {
        std::iter::from_fn(||self.take()).map(|(bytes,flag)|(String::from_utf8(bytes).unwrap(),flag)).collect()
    }
}
impl Extend<PathBuf> for Capture {
    fn extend<T:IntoIterator<Item=PathBuf>>(&mut self, input:T) {
        for p in input { self.push(p); }
    }
}
impl FromIterator<(String,bool)> for Capture {
    fn from_iter<I:IntoIterator<Item=(String,bool)>>(input:I) -> Self {
        let mut stream=Self::default();
        for (expr,strict) in input { stream.append(1,expr.as_bytes(),strict); }
        stream
    }
}
