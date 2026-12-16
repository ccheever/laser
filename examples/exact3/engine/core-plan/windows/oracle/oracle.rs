#![allow(dead_code)]
use std::collections::BTreeMap;
#[derive(Clone, Copy, PartialOrd, Ord, PartialEq, Eq, Debug)]
struct SlotId {slot: u32, generation: u32}
enum Child {Row(usize),Space(usize,f64)}
struct Mounted {slot:Option<SlotId>,child:Child}
struct Children(Vec<SlotId>);
impl Children {
    fn iter(&self)->impl Iterator<Item=SlotId>+'_ {self.0.iter().copied()}
}
struct Turn<'a>(&'a BTreeMap<SlotId,Children>);
impl Turn<'_>{
    fn collection(&self,id:SlotId)->Option<&Children>{self.0.get(&id)}
}
mod state {
    use super::*;
    pub mod list {
        use super::*;
        pub mod generations;
    }
}
fn main(){state::list::generations::harvest()}
