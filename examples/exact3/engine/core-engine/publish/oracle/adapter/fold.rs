#[derive(Default)]
struct Events<T> {
    keys: Vec<u64>,
    values: Vec<u64>,
    pool: Vec<Option<T>>,
}
impl<T> Events<T> {
    fn add(&mut self,key:u64,payload:Option<T>){
        self.keys.push(key);
        self.values.push(if payload.is_some() {self.pool.len() as u64+1} else {0});
        self.pool.push(payload);
    }
    fn apply(&mut self,held:&[u64],table:Table,removals:&mut Vec<Removal>,mut emit:impl FnMut(u64,T),forgets:bool)->Result<(),String>{
        let mut words=vec![0;3*self.keys.len()];
        let count=k::ce_publish_fold(table==Table::Node,held,&self.keys,&self.values,&mut words).unwrap();
        if count==u32::MAX {return Err("a revision table exceeds u32; split the screen".into())}
        for row in words.chunks_exact(3).take(count as usize){
            if row[2]!=0 && !(forgets && row[1]!=0) {
                removals.push(Removal::new(held[row[2] as usize-1],table as u32));
            }
            if row[1]!=0 {emit(row[0],self.pool[row[1] as usize-1].take().unwrap())}
        }
        Ok(())
    }
}
#[derive(Default)]
struct Folded {
    roots:Vec<u32>,
    nodes:Events<Item>,
    entries:Events<(Entry,String)>,
}
