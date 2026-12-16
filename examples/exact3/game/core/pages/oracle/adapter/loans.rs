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
        Some(&self.0.as_ref()?[digit as usize])
    }
    fn at(&mut self, digit: u32) -> &mut T
    where
        T: Default + Clone,
    {
        let cells = self
            .0
            .get_or_insert_with(|| Rc::new(vec![T::default(); 16]));
        &mut Rc::make_mut(cells)[digit as usize]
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
        let path = crate::pages_abi::gc_pages_address(i).unwrap();
        self.0
            .get(path.a)?
            .get(path.b)?
            .get(path.c)?
            .get(path.d)?
            .get(path.e)?
            .get(path.f)?
            .get(path.g)?
            .get(path.h)?
            .as_ref()
    }
    pub(crate) fn at(&mut self, i: u32) -> &mut Option<T> {
        let path = crate::pages_abi::gc_pages_address(i).unwrap();
        self.0
            .at(path.a)
            .at(path.b)
            .at(path.c)
            .at(path.d)
            .at(path.e)
            .at(path.f)
            .at(path.g)
            .at(path.h)
    }
}
