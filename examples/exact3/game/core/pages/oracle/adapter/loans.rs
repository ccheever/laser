// Aligned storage for K-issued u32 tickets. No search, ordering, free
// list or allocation decisions about the logical page tree live here.
// Split the address into eight nibbles. Forking retains one pointer,
// and an edit can detach at most eight arrays of sixteen cells each.
use std::rc::Rc;

#[derive(Clone)]
struct Chunk<T>(Option<Rc<Vec<T>>>);
impl<T> Default for Chunk<T> {
    fn default() -> Self {
        Self(None)
    }
}
impl<T> Chunk<T> {
    fn get(&self, digit: u32) -> Option<&T> {
        Some(&self.0.as_ref()?[(digit & 15) as usize])
    }
    fn at(&mut self, digit: u32) -> &mut T
    where
        T: Default + Clone,
    {
        let cells = self
            .0
            .get_or_insert_with(|| Rc::new(vec![T::default(); 16]));
        &mut Rc::make_mut(cells)[(digit & 15) as usize]
    }
}
type Byte<T> = Chunk<Chunk<T>>;
type Pair<T> = Byte<Byte<T>>;
#[derive(Clone)]
pub(crate) struct Loans<T>(Pair<Pair<Option<T>>>);
impl<T> Default for Loans<T> {
    fn default() -> Self {
        Self(Chunk::default())
    }
}
impl<T: Clone> Loans<T> {
    pub(crate) fn get(&self, i: u32) -> Option<&T> {
        self.0
            .get(i >> 28)?
            .get(i >> 24)?
            .get(i >> 20)?
            .get(i >> 16)?
            .get(i >> 12)?
            .get(i >> 8)?
            .get(i >> 4)?
            .get(i)?
            .as_ref()
    }
    pub(crate) fn at(&mut self, i: u32) -> &mut Option<T> {
        self.0
            .at(i >> 28)
            .at(i >> 24)
            .at(i >> 20)
            .at(i >> 16)
            .at(i >> 12)
            .at(i >> 8)
            .at(i >> 4)
            .at(i)
    }
}
