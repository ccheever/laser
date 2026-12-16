// K owns key bytes, ordering and lookup. Keep the Rust carrier objects
// parallel to its slots until the registry supplies a portable handle.
#[derive(Default)]
struct Registry {
    keys:Vec<u8>,
    ends:Vec<u32>,
    payloads:Vec<(String,Held)>,
}

impl Registry {
    fn locate(&self,name:&str)->(usize,bool) {
        let slot=k::ses_host_locate(&self.keys,&self.ends,name.as_bytes()).unwrap();
        assert_ne!(slot,u64::MAX);
        (slot as u32 as usize,slot>>32!=0)
    }
    fn contains_key(&self,name:&str)->bool {self.locate(name).1}
    fn get(&self,name:&str)->Option<&Held> {
        let (i,found)=self.locate(name);
        found.then(|| &self.payloads[i].1)
    }
    fn get_mut(&mut self,name:&str)->Option<&mut Held> {
        let (i,found)=self.locate(name);
        found.then(|| &mut self.payloads[i].1)
    }
    fn insert(&mut self,name:String,held:Held)->Option<Held> {
        let (i,found)=self.locate(&name);
        if found {return Some(std::mem::replace(&mut self.payloads[i].1,held))}
        let n=self.ends.len() as u32;
        self.ends.push(0);
        self.keys.resize(self.keys.len()+name.len(),0);
        assert!(k::ses_host_register(&mut self.keys,&mut self.ends,n,i as u32,name.as_bytes()).unwrap());
        self.payloads.insert(i,(name,held));
        None
    }
    fn remove(&mut self,name:&str)->Option<Held> {
        let (i,found)=self.locate(name);
        if !found {return None}
        let n=k::ses_host_unregister(&mut self.keys,&mut self.ends,i as u32).unwrap();
        assert_ne!(n,0);
        self.keys.truncate(self.keys.len()-n as usize);
        self.ends.pop();
        Some(self.payloads.remove(i).1)
    }
    fn keys(&self)->impl Iterator<Item=&String> {self.payloads.iter().map(|pair|&pair.0)}
    #[cfg(test)]
    fn clear(&mut self) {*self=Self::default();}
}

#[cfg(test)]
impl std::ops::Index<&str> for Registry {
    type Output=Held;
    fn index(&self,name:&str)->&Held {self.get(name).unwrap()}
}
