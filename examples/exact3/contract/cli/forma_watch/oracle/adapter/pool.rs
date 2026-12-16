// Storage loans have a single session/gesture owner. All allocation offsets,
// hash slots, publication, reclamation and live IDs are chosen in K.
#[derive(Default)]
pub(crate) struct WatchPool {
    pub head:CliFwStore,
    pub rows:Vec<CliFwAtom>,
    pub data:Vec<u8>,
    pub table:Vec<u64>,
}
pub(crate) fn grow<T:Default+Clone>(v:&mut Vec<T>,limit:usize) {
    let n=v.len().saturating_mul(2).max(16).min(limit);
    assert!(n>v.len(),"watch backing exhausted");
    v.resize(n,T::default());
}
impl WatchPool {
    pub fn retry(&mut self,code:i64)->bool {
        let limit=u32::MAX as usize;
        match code {
            -1=>grow(&mut self.data,limit),
            -4=>{
                grow(&mut self.rows,limit);
                let n=self.rows.len().saturating_mul(4).min(limit-1);
                self.table.resize(n,0);
            }
            _=>return false
        }
        true
    }
    pub fn intern(&mut self,key:&[u8],raw:bool)->u32 {
        loop {
            let result=crate::fw::cli_fw_intern(&mut self.head,&mut self.rows,&mut self.data,&mut self.table,key,raw).unwrap();
            if !self.retry(result){return result.try_into().unwrap()}
        }
    }
    pub fn id(&mut self,text:&str)->u32 {self.intern(text.as_bytes(),false)}
    pub fn bytes(&self,id:u32)->&[u8] {
        let r=self.rows[id as usize];
        &self.data[r.first as usize..][..r.size as usize]
    }
    pub fn text(&self,id:u32)->&str {std::str::from_utf8(self.bytes(id)).unwrap()}
}
