// The host loans bytes and row handles. K normalizes platform paths,
// chooses the collision policy, initializes buckets and performs queries.
#[derive(Default)]
pub(crate) struct FeKeys {
    pub(crate) data: Vec<u8>,
    rows: Vec<u32>,
}
impl FeKeys {
    pub(crate) fn push(&mut self,bytes:&[u8],value:u32) {
        let start=self.data.len().try_into().unwrap();
        self.data.extend_from_slice(bytes);
        self.rows.extend([start,self.data.len().try_into().unwrap(),value]);
    }
    pub(crate) fn len(&self)->usize {self.rows.len()/3}
    pub(crate) fn resolve(mut self,insert:usize,paths:bool,last:bool)->Vec<u32>{
        let mut slots=vec![0;4*insert];
        let mut ids=vec![0;self.len()];
        assert_eq!(crate::fe::cli_fe_keys(&mut self.data,&self.rows,insert.try_into().unwrap(),paths,last,&mut slots,&mut ids),
                   Ok(1+ids.len() as i64));
        ids
    }
}
