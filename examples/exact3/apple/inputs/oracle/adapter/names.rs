#[derive(Default)]
struct IdentifierRows {
    entries: Vec<crate::k::AppleIdentifier>,
    text: Vec<u8>,
}
impl IdentifierRows {
    fn push(&mut self,slot:u32,id:u32,name:&str) {
        let n=self.entries.len();
        let used=self.text.len();
        self.entries.push(Default::default());
        self.text.resize(used.checked_add(name.len()).unwrap(),0);
        assert!(crate::k::ai_store_name(&mut self.entries,&mut self.text,
            u32::try_from(n).unwrap(),u32::try_from(used).unwrap(),slot,id,name.as_bytes()).unwrap());
    }
    fn get(&self,index:usize)->Option<(u32,u32,&str)> {
        let row=self.entries.get(index)?;
        let start=usize::try_from(row.start).unwrap();
        let end=usize::try_from(row.start.checked_add(row.len)?).unwrap();
        Some((row.slot,row.node,std::str::from_utf8(&self.text[start..end]).unwrap()))
    }
}
