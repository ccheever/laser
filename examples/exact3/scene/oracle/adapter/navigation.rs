use crate::{Entry,Rows,Ids};
#[cfg(test)]
use std::collections::{BTreeMap,BTreeSet};

#[derive(Clone,Debug,PartialEq)]
pub(crate) struct EntryIndex(Vec<u64>);
impl Default for EntryIndex{
    fn default()->Self {Self(vec![1])}
}
fn pack(e:Entry)->[u64;5]{
    #[cfg(exact_native)] let stack=e.presented_stack;
    #[cfg(not(exact_native))] let stack=0u32;
    [e.visit,e.node as u64 | (e.outlet as u64)<<32,e.order as u64 | (e.column as u64)<<32,
     e.modal_group as u64 | (e.presentation as u64)<<32,stack as u64]
}
impl EntryIndex{
    pub(crate) fn referring(&self,node:u32)->impl Iterator<Item=u64>+'_{
        let span=scene_k::ffi::scene_referring(&self.0,node).unwrap();
        self.0[span as u32 as usize..(span>>32) as usize].chunks_exact(3).map(|k|k[1])
    }
    #[cfg(test)]
    pub(crate) fn refs(&self)->BTreeMap<u32,BTreeSet<u64>>{
        let mut refs=BTreeMap::<u32,BTreeSet<u64>>::new();
        let end=scene_k::ffi::scene_references_end(&self.0).unwrap();
        for row in self.0[1..end as usize].chunks_exact(3){
            refs.entry(row[0] as u32).or_default().insert(row[1]);
        }
        refs
    }
    pub(crate) fn update(&mut self,changes:impl IntoIterator<Item=(Option<Entry>,Option<Entry>)>,
        entries:&Rows<Entry>,covered:&mut Ids,modals:&mut Ids,#[cfg(test)] keep_empty_top:bool){
        #[cfg(not(test))] let keep_empty_top=false;
        let mut input=Vec::new();
        for (old,new) in changes{
            for (present,e) in [(0,old),(1,new)]{
                if let Some(e)=e{input.push(present);input.extend(pack(e))}
            }
        }
        let mut keys=self.0.clone();
        let mut affected=vec![0;1+input.len()];
        let mut visits=vec![0;keys.len()+input.len()];
        keys.resize(keys.len()+5*input.len(),0);
        assert!(scene_k::ffi::scene_index_prepare(&mut keys,&input,cfg!(exact_native),keep_empty_top,
            &mut affected,&mut visits).unwrap());
        let mut responses=Vec::new();
        for v in visits[1..visits[0] as usize].chunks_exact(3){
            #[cfg(test)]
            entries.count(|sample|sample.entry_reads+=1);
            responses.extend(entries.get(&v[0]).map_or([v[0],0,0,0,0],|(e,_)|pack(*e)));
        }
        let mut edits=vec![0;2*(responses.len()/5)];
        keys.resize(keys.len()+3*edits.len(),0);
        assert!(scene_k::ffi::scene_index_finish(&mut keys,&responses,cfg!(exact_native),&mut edits).unwrap());
        keys.truncate(keys[0] as usize);
        self.0=keys;
        for (i,e) in edits.into_iter().enumerate(){
            if e==0{continue}
            let set=if e&1!=0{&mut *modals}else{&mut *covered};
            let id=(e>>1) as u32;
            if i%2==0{set.remove(&id);}else{set.insert(id);}
        }
    }
}
