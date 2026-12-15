use crate::{k, result};
impl OwnedAnimatedModel {
    pub fn read(bytes: Vec<u8>) -> Result<Self, Refused> {
        crate::count(bytes.len())?;
        let mut state = [u32::MAX, 0];
        let mut pairs = [0; 28];
        result(k::ga_owner_open(&bytes, 0, &mut state, &mut pairs).unwrap())?;
        let span = |i: usize| (pairs[2 * i] as usize, pairs[2 * i + 1] as usize);
        Ok(Self {
            bytes,
            state,
            geometry: std::array::from_fn(span),
            sections: std::array::from_fn(|i| span(i + 6)),
        })
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes[..k::ga_owner_bytes(&self.state).unwrap() as usize]
    }
    pub fn view(&self) -> AnimatedModel<'_> {
        self.borrow_with(|| {})
    }
    fn borrow_with(&self, mut visit: impl FnMut()) -> AnimatedModel<'_> {
        let mut pairs = [0; 28];
        for (dst, &(lo, hi)) in pairs
            .chunks_exact_mut(2)
            .zip(self.geometry.iter().chain(&self.sections))
        {
            dst.copy_from_slice(&[lo.try_into().unwrap(), hi.try_into().unwrap()]);
        }
        let mut loans = [0; 28];
        result(k::ga_owner_loans(&self.state, &pairs, &mut loans).unwrap()).unwrap();
        let mut lend = |i: usize| {
            visit();
            &self.bytes[loans[2 * i] as usize..loans[2 * i + 1] as usize]
        };
        AnimatedModel {
            geometry: ModelRecord {
                sections: std::array::from_fn(&mut lend),
            },
            sections: std::array::from_fn(|i| lend(i + 6)),
        }
    }
}
impl Drop for OwnedAnimatedModel {
    fn drop(&mut self) {
        if k::ga_owner_release(&mut self.state).unwrap() == 0 {
            drop(std::mem::take(&mut self.bytes));
        }
    }
}
