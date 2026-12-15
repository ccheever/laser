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
        let end=n.checked_add(4).and_then(|a|a.checked_add(s.len())).expect("cursor log length");
        let offset=u32::try_from(n).expect("cursor offset");
        u32::try_from(end).expect("cursor log exceeds the ABI");
        self.0.resize(end,0);
        assert!(k::eo_store_cursor(&mut self.0,offset,s.as_bytes()).unwrap());
    }
}
