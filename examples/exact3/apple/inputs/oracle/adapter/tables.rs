// K owns the row layout, ordering, lookup, overwrite, deletion and retention.
// The Vec lends storage. The host retains typed payloads and drop glue.
#[derive(Default,Clone)]
struct InputRows(Vec<crate::k::AiRow>);
impl InputRows {
    fn put(&mut self,key:u64,generation:u64,sequence:u64,lo:f64,hi:f64)->i64 {
        let n=u32::try_from(self.0.len()).unwrap();
        self.0.push(Default::default());
        let at=crate::k::ai_table_put(&mut self.0,n,key,generation,sequence,lo,hi).unwrap();
        assert_ne!(at,-1);
        if at<0 { self.0.pop(); }
        at
    }
    fn row(&self,node:u32)->Option<&crate::k::AiRow> {
        let i=crate::k::ai_table_get(&self.0,u64::from(node)).unwrap();
        Some(&self.0[usize::try_from(i).ok()?])
    }
    fn get(&self,node:&u32)->Option<&f64> {self.row(*node).map(|r|&r.lo)}
    fn interval(&self,node:u32)->Option<(f64,f64)> {self.row(node).map(|r|(r.lo,r.hi))}
    fn is_empty(&self)->bool {self.0.is_empty()}
    fn acknowledge(&mut self,through:u64){
        let keep=crate::k::ai_pending_edits(&mut self.0,through).unwrap();
        self.0.truncate(usize::try_from(keep).unwrap());
    }
}

// Exchanges, reader documents and list placements all follow K's
// insertion, overwrite and removal indices. No host search structure.
type InputExchanges=InputHandles<Exchange>;
#[derive(Clone)]
struct InputHandles<T>(InputRows,Vec<T>);
impl<T> Default for InputHandles<T> {
    fn default()->Self {Self(InputRows::default(),Vec::new())}
}
impl<T> InputHandles<T> {
    fn insert(&mut self,key:impl Into<u64>,payload:T){
        let at=self.0.put(key.into(),0,0,0.,0.);
        if at<0 {self.1[usize::try_from(-2-at).unwrap()]=payload}
        else {self.1.insert(usize::try_from(at).unwrap(),payload)}
    }
    fn remove<K:Copy+Into<u64>>(&mut self,key:&K)->Option<T>{
        let at=crate::k::ai_table_remove(&mut self.0.0,(*key).into()).unwrap();
        let index=usize::try_from(at).ok()?;
        self.0.0.pop().unwrap();
        Some(self.1.remove(index))
    }
    fn get(&self,key:&u32)->Option<&T>{
        let index=crate::k::ai_table_get(&self.0.0,u64::from(*key)).unwrap();
        Some(&self.1[usize::try_from(index).ok()?])
    }
    fn is_empty(&self)->bool {self.0.is_empty()}
}
impl<T> FromIterator<(u32,T)> for InputHandles<T> {
    fn from_iter<I:IntoIterator<Item=(u32,T)>>(rows:I)->Self {
        let mut map=Self::default();
        for (key,value) in rows {map.insert(key,value)}
        map
    }
}
