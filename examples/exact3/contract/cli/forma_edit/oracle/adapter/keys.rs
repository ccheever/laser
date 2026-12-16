// The host loans bytes and row handles. K normalizes platform paths,
// chooses the collision policy, initializes buckets and performs queries.
#[derive(Default)]
pub(crate) struct FeKeys {
    data: Vec<u8>,
    rows: Vec<u32>,
}
impl FeKeys {
    pub(crate) fn push(&mut self,bytes:&[u8],value:u32) {
        let start=self.data.len().try_into().unwrap();
        self.data.extend_from_slice(bytes);
        self.rows.extend([start,self.data.len().try_into().unwrap(),value]);
    }
    pub(crate) fn len(&self)->usize {self.rows.len()/3}
    pub(crate) fn resolve(&mut self,insert:usize,paths:bool,last:bool)->Vec<u32>{
        let mut slots=vec![0;insert.saturating_mul(4).min((u32::MAX-1) as usize)];
        let mut ids=vec![0;self.len()];
        assert_eq!(crate::fe::cli_fe_keys(&mut self.data,&self.rows,insert.try_into().unwrap(),paths,last,&mut slots,&mut ids),
                   Ok(1+ids.len() as i64));
        ids
    }
}

impl FeKeys {
    pub(crate) fn find<'a>(keys:impl Iterator<Item=&'a str>, queries:impl Iterator<Item=&'a str>,last:bool)->Vec<u32>{
        let mut table=Self::default();
        for key in keys {table.push(key.as_bytes(),table.len().try_into().unwrap())}
        let count=table.len();
        for q in queries {table.push(q.as_bytes(),u32::MAX)}
        table.resolve(count,false,last).split_off(count)
    }
    pub(crate) fn style<'a>(file:&'a contract_syntax::File,name:&str)->Option<&'a contract_syntax::StyleDecl>{
        let id=Self::find(file.styles.iter().map(|s|s.name.as_str()),std::iter::once(name),false)[0];
        file.styles.get(id as usize)
    }
}
