// Only page and column storage are used. The unreachable slot
// allocator references a journal. Make a journal impossible to construct.
use super::*;
pub enum Undo {
    MetaPage(u32),
}
pub enum TxnJournal {}
pub struct DedupStamp(pub u64);
impl TxnJournal {
    pub fn reserve_one(&mut self) -> Result<(), CoreFault> {
        match *self {}
    }
    pub fn record(&mut self, _: Undo) {
        match *self {}
    }
    pub fn before_meta(&mut self, _: u32, _: slot::Meta) -> Result<(), CoreFault> {
        match *self {}
    }
    pub fn before_heads(&mut self, _: slot::Heads) -> Result<(), CoreFault> {
        match *self {}
    }
}
