use super::*;

pub(super) struct RunPatch {
    pub runs: Vec<(usize, usize, usize)>,
    pub len: usize,
    pub inserted: Vec<(usize, String)>,
}
pub(super) fn triples(runs:&[(usize,usize,usize)])->Vec<u32>{
    runs.iter().flat_map(|&(a,b,c)|[a as u32,b as u32,c as u32]).collect()
}
impl RunPatch{
    pub(super) fn map_old(&self,old_idx:usize)->Option<usize>{
        abi::cp_rows_map_old(&triples(&self.runs),old_idx as u32).unwrap().checked_sub(1).map(|p|p as usize)
    }
    pub(super) fn index_of(&self,id:&str,old_at:&index::PositionMap)->Option<usize>{
        let entries:Vec<_>=self.inserted.iter().flat_map(|(i,k)|[*i as u32,u32::from(abi::cp_rows_identical(3,3,0,0,k.as_bytes(),id.as_bytes()).unwrap())]).collect();
        abi::cp_rows_index_of(&triples(&self.runs),&entries,old_at.get(id).map_or(u32::MAX,|i|i as u32)).unwrap().checked_sub(1).map(|p|p as usize)
    }
    pub(super) fn identities<'a>(&'a self,kept:&'a [Kept])->Vec<&'a str>{
        let mut selected=vec![0;self.len];
        let inserted:Vec<_>=self.inserted.iter().map(|(i,_)|*i as u32).collect();
        assert_eq!(abi::cp_rows_identities(&triples(&self.runs),&inserted,kept.len() as u32,&mut selected).unwrap(),0);
        selected.into_iter().map(|i|{
            let i=i as usize;
            if i<kept.len(){kept[i].identity.as_str()}else{self.inserted[i-kept.len()].1.as_str()}
        }).collect()
    }
}
impl Rows {
    pub(super) fn structure_runs(&self,turn:&Turn<'_>,runs:&[(usize,usize,usize)],new_len:usize,keyed:&[(usize,Keyed)],tracker:&Recurring<'_>,patch:&mut Patch)->(Vec<Placed<Value>>,Vec<(usize,Placed<Value>)>){
        let facts:Vec<_>=keyed.iter().flat_map(|(i,k)|[*i as u32,self.at.get(&k.identity).map_or(u32::MAX,|i|i as u32)]).collect();
        let n=runs.len()+keyed.len();
        let mut sorted=vec![0;3*n];
        let mut by_old=vec![0;3*n];
        let mut additions=vec![0;facts.len()];
        let mut gone=vec![0;2*(n+1)];
        let mut flags=vec![0;n];
        let mut counts=[0;4];
        assert_eq!(abi::cp_rows_structure_runs(self.kept.len() as u32,new_len as u32,&triples(runs),&facts,&mut sorted,&mut by_old,&mut additions,&mut gone,&mut flags,&mut counts).unwrap(),0);
        #[cfg(debug_assertions)]
        tracker.1.set(tracker.1.get()+u64::from(counts[3]));
        let inserted:Vec<_>=additions[..2*counts[1] as usize].chunks_exact(2).map(|a|(a[0] as usize,keyed[a[1] as usize].1.identity.clone())).collect();
        let mut edits=Vec::new();
        let mut placed=Vec::new();
        let sorted=&sorted[..3*counts[0] as usize];
        let gone=&gone[..2*counts[2] as usize];
        let flags=&flags[..counts[0] as usize];
        let mut cursor=[0;5];
        loop {
            let action=abi::cp_rows_edit(sorted,gone,flags,new_len as u32,counts[1],&mut cursor).unwrap();
            match action {
                0=>break,
                1=>{
                    let k=&self.kept[cursor[2] as usize];
                    for &slot in &k.payload.slots(){
                        subtree(turn,slot,&mut patch.dropped);
                        edits.push(Placed::Delete(slot));
                    }
                    patch.replaced.push(prefix(&self.path,&k.identity));
                    patch.kept.push((k.identity.clone(),None));
                }
                2=>{
                    let id=self.kept[cursor[2] as usize].payload.slot(0);
                    edits.push(Placed::Move{id,to:cursor[3]});
                    placed.push((cursor[4] as usize,Placed::Move{id,to:cursor[4]}));
                }
                _=>unreachable!(),
            }
        }
        let runs=sorted.chunks_exact(3).map(|r|(r[0] as usize,r[1] as usize,r[2] as usize)).collect();
        patch.runs=Some(RunPatch{runs,len:new_len,inserted});
        (edits,placed)
    }
}
impl Recurring<'_>{
    fn query(&self,op:u32,present:bool,same:bool,own:bool,appending:bool)->bool{
        let r=abi::cp_rows_recurring(op,present,same,own,self.0.width==Some(1),self.0.duplicates,self.0.positions,appending).unwrap();
        if r&2!=0{self.visit();}
        r&1!=0
    }
}
impl exact_core_regions::template::Kept for Recurring<'_>{
    fn identity(&self,index:usize,key:&Value)->Option<String>{
        let k=self.0.kept.get(index);
        self.query(0,k.is_some(),k.is_some_and(|v|equivalent(&v.key,key)),false,false).then(||k.unwrap().identity.clone())
    }
    fn stands(&self,index:usize,item:&Value)->Option<usize>{
        let k=self.0.kept.get(index);
        self.query(1,k.is_some(),k.is_some_and(|v|identical(&v.item,item)),k.is_some_and(|v|v.payload.own()),false).then(||k.unwrap().payload.key_bytes())
    }
    fn at(&self,index:usize)->&str{
        assert!(self.query(2,index<self.0.kept.len(),false,false,false));
        &self.0.kept[index].identity
    }
    fn unique_len(&self,appending:bool)->Option<usize>{
        self.query(3,false,false,false,appending).then_some(self.0.kept.len())
    }
    fn identity_index(&self,id:&str)->Option<usize>{
        self.0.at.get(id)
    }
}
