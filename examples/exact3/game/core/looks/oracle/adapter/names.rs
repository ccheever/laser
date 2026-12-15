use crate::gc;
use std::cell::RefCell;

#[derive(Clone, Default)]
pub struct Names(RefCell<Vec<u64>>, RefCell<Vec<u8>>);

fn packed_size(used:u64, len:usize) -> usize {
    let len=u32::try_from(len).expect("capacity overflow");
    let start=u32::try_from(used).expect("capacity overflow");
    start.checked_add(len).expect("capacity overflow") as usize
}

impl Names {
    fn call(&self, name: &str, op: u32, at: usize) -> Option<usize> {
        let mut words = self.0.borrow_mut();
        let mut bytes = self.1.borrow_mut();
        if words.is_empty() {
            words.resize(6, 0);
        }
        let status=gc::gc_looks_name_op(&mut words, &mut bytes, name.as_bytes(), op, u64::try_from(at).unwrap()).unwrap();
        match status {
            0 => None,
            1 => Some(usize::try_from(words[5]).unwrap()),
            4 => panic!("attempt to add with overflow"),
            _ => panic!("invalid name index operation {status}"),
        }
    }

    pub fn reserve(&mut self, additional: usize) {
        let words=self.0.get_mut();
        let count=words.first().copied().unwrap_or_default();
        let need=gc::gc_publish_names_reserve(count.try_into().unwrap(), additional.try_into().unwrap(),
            words.get(4)==Some(&2)).unwrap();
        assert_ne!(need,0,"capacity overflow");
        if words.len()<need as usize { words.resize(need as usize,0); }
    }

    pub fn get(&self, name:&str) -> Option<usize> {
        self.call(name,0,0)
    }
    pub fn insert(&mut self, name:&'static str, at:usize) {
        self.reserve(1);
        let size=packed_size(self.0.get_mut()[1],name.len());
        if self.1.get_mut().len()<size { self.1.get_mut().resize(size,0); }
        self.call(name,1,at);
    }
    pub fn remove(&mut self, name:&str) -> Option<usize> {
        self.reserve(0);
        self.call(name,2,0)
    }
    pub fn work(&self) -> [u64;2] {
        [0,1].map(|i|gc::gc_publish_names_work(&self.0.borrow(),i).unwrap())
    }
    pub fn seed_linear_search(&self) { self.call("",4,0); }
    pub fn seed_withdrawal_rebuild(&self) { self.call("",5,0); }
}

impl crate::Looks {
    pub fn publication_name_work(&self) -> [u64;2] {
        let empty=Names::default();
        self.publication_rows().map_or(&empty,|r|&r.names).work()
    }
    pub fn seed_publication_name_work(&self, counts:[u64;2]) {
        let seeded=match self.publication_rows() {
            Some(rows)=>{
                rows.names.call("",3,0);
                gc::gc_looks_seed_publication_name_work(&mut rows.names.0.borrow_mut(),counts[0],counts[1])
            }
            None=>gc::gc_looks_seed_publication_name_work(&mut [],counts[0],counts[1]),
        };
        assert!(seeded.unwrap(),"publication work needs a presented publication");
    }
}
