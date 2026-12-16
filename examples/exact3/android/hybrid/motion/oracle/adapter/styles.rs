#[derive(Default)]
pub(crate) struct Styles(crate::ah_rows::Rows);

impl Styles {
    pub fn get(&self, id: &u32) -> Option<(u8, [u32; 6])> {
        self.0
            .get(*id)
            .map(|v| (v[0] as u8, v[1..].try_into().unwrap()))
    }
    pub fn insert(&mut self, id: u32, (mask, values): (u8, [u32; 6])) {
        let mut row = [0; 7];
        row[0] = mask.into();
        row[1..].copy_from_slice(&values);
        self.0.set(id, Some(&row))
    }
    pub fn remove(&mut self, id: &u32) {
        self.0.set(*id, None)
    }
    pub fn clear(&mut self) {
        self.0.clear()
    }
}
