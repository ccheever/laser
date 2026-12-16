// K owns the AVL root, links, free list and ordered iteration. The
// issuer lends typed payload storage at the slot K returns.
struct ViewMap<V>{
    rows:ResourceIndex<V>,
    #[cfg(debug_assertions)] comparisons:Cell<u64>,
    #[cfg(debug_assertions)] linear:bool,
}
impl<V> Default for ViewMap<V>{
    fn default()->Self{
        Self{rows:ResourceIndex::default(),
            #[cfg(debug_assertions)] comparisons:Cell::new(0),
            #[cfg(debug_assertions)] linear:false}
    }
}
impl<V> ViewMap<V>{
    #[cfg(debug_assertions)]
    fn set_fault(&mut self,fault:exact_game_core::data::IndexFault){
        self.linear=matches!(fault,exact_game_core::data::IndexFault::Linear);
    }
    #[cfg(debug_assertions)]
    fn comparisons(&self)->u64{self.comparisons.get()}
    fn get(&self,id:u32)->Option<&V>{
        #[cfg(debug_assertions)] let linear=self.linear;
        #[cfg(not(debug_assertions))] let linear=false;
        let found=k::rc_name_find(&self.rows.tree,&self.rows.nodes,id,linear).unwrap();
        #[cfg(debug_assertions)] self.comparisons.set(self.comparisons.get()+(found>>32));
        self.rows.values.get(found as u32 as usize)?.as_ref()
    }
    fn get_mut(&mut self,id:u32)->Option<&mut V>{self.rows.get_mut(u64::from(id))}
    fn contains_key(&self,id:u32)->bool{self.get(id).is_some()}
    fn set(&mut self,id:u32,row:V){self.rows.put(u64::from(id),row);}
    fn remove(&mut self,id:u32)->Option<V>{self.rows.remove(u64::from(id))}
    #[cfg(debug_assertions)]
    fn values(&self)->impl Iterator<Item=&V>{self.rows.values.iter().flatten()}
}
// Per-view names are compile-time strings. Lend their bytes to K
// instead of packing address identity or interning on each lookup.
#[derive(Default)]
struct NameRows(Vec<(&'static str,Named)>);
impl NameRows {
    fn position(&self,key:&str)->Result<usize,usize>{
        let mut p=crate::rc_native::RcNameProbe{lo:0,end:self.0.len().try_into().unwrap()};
        loop{
            let at=k::rc_name_probe(p).unwrap();
            if at>>32!=0{return Err(at as u32 as usize)}
            let name=self.0[at as usize].0;
            match k::rc_name_step(&mut p,at as u32,name.as_bytes(),key.as_bytes()).unwrap(){
                0|2=>(),1=>return Ok(at as usize),_=>unreachable!()
            }
        }
    }
    fn insert(&mut self,key:&'static str,value:Named)->Option<Named>{
        match self.position(key){
            Ok(i)=>Some(std::mem::replace(&mut self.0[i].1,value)),
            Err(i)=>{self.0.insert(i,(key,value));None}
        }
    }
    fn get(&self,key:&str)->Option<&Named>{Some(&self.0[self.position(key).ok()?].1)}
    fn get_mut(&mut self,key:&str)->Option<&mut Named>{
        let i=self.position(key).ok()?;
        Some(&mut self.0[i].1)
    }
    fn values(&self)->impl Iterator<Item=&Named>{self.0.iter().map(|e|&e.1)}
    fn drain(&mut self)->impl Iterator<Item=(&'static str,Named)>+'_ {self.0.drain(..)}
}
impl ResourceIndex<Inputs> {
    fn retire_groups(&mut self,w:&mut Writer,old:&Named){
        let view=sample_token(old.view);
        let depth=old.attachment.map(|a|sample_token(a.1));
        let mut key=None;
        loop{
            let next=k::rc_name_after(&self.tree,&self.nodes,key.is_none(),key.unwrap_or(0)).unwrap();
            if next==u64::MAX{break}
            let pipeline=(next>>32) as u32;
            let (group,held)=self.values[next as u32 as usize].as_ref().unwrap();
            let hit=k::rc_sampling_release(held,view,depth.unwrap_or(0)).unwrap();
            if k::rc_named_retire(hit==1,depth.is_some(),hit==2).unwrap(){
                w.destroy(Kind::BindGroup,*group);
                self.remove(u64::from(pipeline)).unwrap();
            }
            key=Some(pipeline);
        }
    }
}
fn sample_token(h:Handle<TextureView>)->u64{u64::from(h.index)|(u64::from(h.generation)<<32)}
