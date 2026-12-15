#[derive(Default)]
struct Cursors(Vec<u8>);
impl Cursors {
    fn contains(&self,s:&str)->bool {
        match k::eo_cursor(&self.0,s.as_bytes()).unwrap(){
            1=>true,2=>false,_=>unreachable!("truncated page log"),
        }
    }
    fn insert(&mut self,s:String) {
        let n=self.0.len();
        self.0.resize(n+4+s.len(),0);
        assert!(k::eo_store_cursor(&mut self.0,n as u32,s.as_bytes()).unwrap());
    }
}
