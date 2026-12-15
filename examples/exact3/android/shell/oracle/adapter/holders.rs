#[derive(Default)]
struct Holders {
    tokens: Vec<i64>,
    slots: Vec<Holder>,
}
impl Holders {
    fn len(&self) -> usize {
        self.slots.len()
    }
    #[cfg(test)]
    fn keys(&self) -> impl Iterator<Item = &i64> {
        self.tokens.iter()
    }
    fn locate(&self, key: i64) -> Option<usize> {
        let pos = ash::ash_lookup(&self.tokens, self.len().try_into().unwrap(), key).unwrap();
        (pos & 1 != 0).then_some((pos >> 1) as usize)
    }
    fn insert(&mut self, key: i64, slot: Holder) {
        let count = self.len().try_into().unwrap();
        u32::try_from(self.len() + 1).expect("holder loan exceeds the K slice length");
        self.tokens.push(0);
        let pos = ash::ash_index(&mut self.tokens, count, key, false).unwrap();
        let i = (pos >> 1) as usize;
        if pos & 1 == 0 {
            self.slots.insert(i, slot);
        } else {
            self.tokens.pop();
            self.slots[i] = slot;
        }
    }
    fn remove(&mut self, key: &i64) -> Option<Holder> {
        let count = self.len().try_into().unwrap();
        let pos = ash::ash_index(&mut self.tokens, count, *key, true).unwrap();
        if pos & 1 == 0 {
            return None;
        }
        self.tokens.pop();
        Some(self.slots.remove((pos >> 1) as usize))
    }
    fn get_mut(&mut self, key: &i64) -> Option<&mut Holder> {
        let i = self.locate(*key)?;
        self.slots.get_mut(i)
    }
}
impl std::ops::Index<&i64> for Holders {
    type Output = Holder;
    fn index(&self, key: &i64) -> &Holder {
        &self.slots[self.locate(*key).unwrap()]
    }
}
