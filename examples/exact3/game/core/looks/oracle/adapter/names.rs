use crate::gc;
use std::cell::RefCell;

type Entry=(&'static str,usize);
#[derive(Clone,Default)]
pub struct Names(RefCell<[u64;8]>,Vec<Entry>);

impl Names {
    fn request(&self, op:u32, key:&str)->(u32,usize,usize) {
        let mut s=self.0.borrow_mut();
        let n=self.1.len() as u64;
        let mut action=gc::gc_looks_directory_step(&mut *s,op,n,false,&[],&[],false).unwrap();
        while action==1 {
            let at=usize::try_from(s[5]).unwrap();
            let start=usize::try_from(s[6]).unwrap();
            let held=&self.1[at].0.as_bytes()[start..];
            let key=&key.as_bytes()[start..];
            let width=u32::MAX as usize;
            action=gc::gc_looks_directory_step(&mut *s,op,n,true,
                &held[..held.len().min(width)],&key[..key.len().min(width)],
                held.len()>width || key.len()>width).unwrap();
        }
        match action {
            0=>panic!("invalid name request"),
            8=>panic!("attempt to add with overflow"),
            _=>(action,usize::try_from(s[5]).unwrap(),usize::try_from(s[7]).unwrap()),
        }
    }

    pub fn reserve(&mut self, additional:usize) {
        if !gc::gc_looks_directory_reserve(self.1.len() as u64,additional as u64,
            std::mem::size_of::<Entry>() as u64,isize::MAX as u64).unwrap() {
            panic!("capacity overflow");
        }
        self.1.reserve(additional);
    }
    pub fn get(&self, name:&str)->Option<usize> {
        let (action,slot,_)=self.request(0,name);
        match action { 2=>None,3=>Some(self.1[slot].1),_=>unreachable!() }
    }
    pub fn insert(&mut self, name:&'static str, at:usize) {
        let (action,slot,count)=self.request(1,name);
        match action {
            4=>self.1[slot].1=at,
            5=>{
                self.1.push((name,at));
                self.1.copy_within(slot..slot+count,slot+1);
                self.1[slot]=(name,at);
            }
            _=>unreachable!(),
        }
    }
    pub fn remove(&mut self, name:&str)->Option<usize> {
        let (action,slot,count)=self.request(2,name);
        if action==2 {return None;}
        let result=self.1[slot].1;
        self.1.copy_within(slot+1..slot+1+count,slot);
        self.1.pop();
        match action {
            6=>(),
            7=>self.1=self.1.clone(),
            9=>panic!("attempt to add with overflow"),
            _=>unreachable!(),
        }
        Some(result)
    }
    pub fn work(&self)->[u64;2] {
        [0,1].map(|i|gc::gc_publish_names_work(&*self.0.borrow(),i).unwrap())
    }
    pub fn seed_linear_search(&self) {assert_eq!(self.request(4,"").0,10);}
    pub fn seed_withdrawal_rebuild(&self) {assert_eq!(self.request(5,"").0,10);}
}

impl crate::Looks {
    pub fn publication_name_work(&self) -> [u64;2] {
        let empty=Names::default();
        self.publication_rows().map_or(&empty,|r|&r.names).work()
    }
    pub fn seed_publication_name_work(&self, counts:[u64;2]) {
        let seeded=match self.publication_rows() {
            Some(rows)=>gc::gc_looks_seed_publication_name_work(&mut *rows.names.0.borrow_mut(),counts[0],counts[1]),
            None=>gc::gc_looks_seed_publication_name_work(&mut [],counts[0],counts[1]),
        };
        assert!(seeded.unwrap(),"publication work needs a presented publication");
    }
}
