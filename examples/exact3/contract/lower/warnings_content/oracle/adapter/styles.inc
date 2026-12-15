type Key=(Span,u32,String);
type Value=Option<TextStyle>;
pub(crate) struct TextStyles{
    keys:Vec<u8>,
    rows:Vec<u32>,
    values:Vec<(Key,Value)>,
}
fn append(dst:&mut Vec<u8>,(s,i,tag):&Key)->u32{
    let start=dst.len().try_into().unwrap();
    for v in [s.line,s.col,s.end_col,s.source_id,*i,tag.len().try_into().unwrap()]{dst.extend(v.to_le_bytes());}
    dst.extend(tag.as_bytes());
    start
}
impl TextStyles{
    pub(crate) fn new()->Self{Self{keys:vec![],rows:vec![],values:vec![]}}
    fn find(&self,key:&Key)->(usize,usize){
        let mut keys=self.keys.clone();
        let start=append(&mut keys,key);
        let r=super::wc::api::cl_warnings_style_find(&keys,&self.rows,self.values.len() as u32,start).unwrap();
        assert_ne!(r,u64::MAX);
        ((r>>32) as usize,r as u32 as usize)
    }
    pub(crate) fn get(&self,key:&Key)->Option<&Value>{
        self.values.get(self.find(key).1).map(|v|&v.1)
    }
    pub(crate) fn range(&self,start:std::ops::RangeFrom<Key>)->impl Iterator<Item=(&Key,&Value)>{
        self.rows[self.find(&start.start).0*2..].chunks_exact(2).map(|pair|{
            let (k,v)=&self.values[pair[1] as usize];
            (k,v)
        })
    }
    pub(crate) fn entry(&mut self,key:Key)->Entry<'_>{
        let p=append(&mut self.keys,&key);
        let size=self.values.len();
        self.rows.resize(2*size+2,0);
        let slot=super::wc::api::cl_warnings_style_insert(&self.keys,&mut self.rows,size.try_into().unwrap(),p).unwrap() as usize;
        assert!(slot<=size);
        if slot<size{
            self.keys.truncate(p as usize);
            self.rows.truncate(2*size);
        }
        Entry{map:self,key,slot}
    }
}
pub(crate) struct Entry<'a>{
    map:&'a mut TextStyles,
    key:Key,
    slot:usize,
}
impl Entry<'_>{
    pub(crate) fn and_modify(self,f:impl FnOnce(&mut Value))->Self{
        if let Some(pair)=self.map.values.get_mut(self.slot){f(&mut pair.1);}
        self
    }
    pub(crate) fn or_insert(self,v:Value){
        if self.slot==self.map.values.len(){self.map.values.push((self.key,v));}
    }
}
