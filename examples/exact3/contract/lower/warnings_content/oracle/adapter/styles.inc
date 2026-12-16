type Key=(Span,u32,String);
type Value=Option<TextStyle>;
pub(crate) struct TextStyles{
    keys:Vec<u8>,
    rows:Vec<u32>,
    values:Vec<(Key,Value)>,
    slots:Vec<u32>,
}
fn append(dst:&mut Vec<u8>,(s,i,tag):&Key)->u32{
    let start=u32::try_from(dst.len()).unwrap();
    start.checked_add(24).and_then(|n|n.checked_add(u32::try_from(tag.len()).ok()?)).expect("style key extent");
    for v in [s.line,s.col,s.end_col,s.source_id,*i,tag.len().try_into().unwrap()]{dst.extend(v.to_le_bytes());}
    dst.extend(tag.as_bytes());
    start
}
impl TextStyles{
    pub(crate) fn new()->Self{Self{keys:vec![],rows:vec![],values:vec![],slots:vec![]}}
    fn find(&self,key:&Key)->(usize,usize){
        let mut query=Vec::with_capacity(24+key.2.len());
        append(&mut query,key);
        let r=super::wc::api::cl_warnings_style_lookup(&self.keys,&self.rows,u32::try_from(self.values.len()).unwrap(),&query).unwrap();
        assert_ne!(r,u64::MAX);
        ((r>>32) as usize,r as u32 as usize)
    }
    // The nodes callback and width visitor borrow the actual Attr values.
    // Only the K payload table maps slots to a live job value or unknown.
    fn value(&self,slot:usize)->&Value{
        let handle=super::wc::api::cl_warnings_style_value(&self.slots,u32::try_from(slot).unwrap(),2).unwrap();
        if handle==0 {return &None;}
        &self.values[(handle-1) as usize].1
    }
    fn publish(&mut self,slot:usize){
        let flag=|v:Option<bool>|v.map_or(0,|b|1+b as u32);
        let id=u32::try_from(slot).unwrap().checked_add(1).unwrap();
        let (native,font,layout,parent)=match &self.values[slot].1 {
            None=>(0,0,0,0),
            Some(v)=>(flag(v.native),if v.font.is_some(){id}else{0},id,flag(v.parent_horizontal_flex))
        };
        self.slots.resize(4*self.values.len(),0);
        let result=super::wc::api::cl_warnings_style_store(&mut self.slots,u32::try_from(slot).unwrap(),native,font,layout,parent).unwrap();
        assert_eq!(result,u32::try_from(slot).unwrap());
    }
    pub(crate) fn get(&self,key:&Key)->Option<&Value>{
        let slot=self.find(key).1;
        (slot!=u32::MAX as usize).then(||self.value(slot))
    }
    pub(crate) fn range(&self,start:std::ops::RangeFrom<Key>)->impl Iterator<Item=(&Key,&Value)>{
        self.rows[self.find(&start.start).0*2..].chunks_exact(2).map(|pair|{
            let i=pair[1] as usize;
            (&self.values[i].0,self.value(i))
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
        self.map.publish(self.slot);
    }
}
