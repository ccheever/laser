
#[derive(Default)]
struct Kept(Vec<u8>,u32);

impl Kept{
    fn add(&mut self,hash:BlobDigest){
        self.0.resize((self.1 as usize+1)*32,0);
        match delivery_k::collection::del_keep(&mut self.0,self.1,&hash,true).unwrap(){
            1=>{},2=>self.1+=1,_=>unreachable!()
        }
    }
    fn contains(&mut self,hash:BlobDigest)->bool{
        delivery_k::collection::del_keep(&mut self.0,self.1,&hash,false).unwrap()==1
    }
}

impl RetentionCheckpoint{
    fn contains(&self,digest:BlobDigest)->bool{
        let mut bytes=[0;96];
        for (i,(key,_)) in self.roots.iter().enumerate(){bytes[i*32..i*32+32].copy_from_slice(key);}
        let n=self.roots.len();
        delivery_k::files::del_lookup(&bytes[..n*32],&digest).unwrap() as usize!=n
    }
}
