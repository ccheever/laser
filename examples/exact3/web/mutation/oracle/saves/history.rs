#[derive(Default)]
pub(super) struct Histories {
    bytes:Vec<u8>,
    ends:Vec<u32>,
    first:Vec<u32>,
    seen:std::collections::BTreeMap<Vec<u8>,u32>,
}
impl Histories {
    pub(super) fn push(&mut self,bytes:&[u8]){
        let index=u32::try_from(self.ends.len()).unwrap();
        self.first.push(*self.seen.entry(bytes.to_owned()).or_insert(index));
        self.bytes.extend_from_slice(bytes);
        self.ends.push(self.bytes.len().try_into().unwrap());
    }
    pub(super) fn digest(&mut self,bytes:&[u8],rust:&[u8]){
        let mut hash=[0u8;32];
        assert_eq!(k::web_mutation_digest(bytes,&mut hash).unwrap(),32);
        assert_eq!(hash,rust,"candidate {}",self.ends.len());
        self.push(&hash);
    }
    pub(super) fn check(&self)->Vec<[usize;2]>{
        let mut first=vec![0;self.ends.len()];
        let mut ranges=vec![0;self.ends.len()*2];
        let n=k::web_mutation_histories(&self.bytes,&self.ends,&mut first,&mut ranges).unwrap();
        assert!(n>=0);
        assert_eq!(first,self.first);
        let result:Vec<_>=ranges[..n as usize*2].chunks_exact(2).map(|r|[r[0] as usize,r[1] as usize]).collect();
        assert_eq!(result.iter().map(|r|r[1]-r[0]).sum::<usize>(),self.seen.len());
        println!("mutation_histories {} {} {}",self.ends.len(),self.seen.len(),result.len());
        result
    }
}

pub(super) fn distinct(rows:&[Scenario])->bool{
    let mut histories=Histories::default();
    for s in rows {
        let t=super::saves::trace(s);
        let bytes=serde_json::to_vec(&serde_json::json!({"program":super::saves_product::source(s),
            "steps":t["steps"],"expected":t["expected"]})).unwrap();
        histories.push(&bytes);
    }
    histories.check().iter().map(|r|r[1]-r[0]).sum::<usize>()==rows.len()
}
