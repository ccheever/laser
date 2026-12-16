use crate::ah_k as k;

pub struct Rows {
    dir: Vec<u32>,
    data: Vec<u32>,
}

impl Default for Rows {
    fn default() -> Self {
        let mut store = Self {
            dir: vec![0],
            data: vec![],
        };
        store.clear();
        store
    }
}
impl Rows {
    pub fn clear(&mut self) {
        assert!(k::ah_index_reset(&mut self.dir).unwrap())
    }
    pub fn get(&self, id: u32) -> Option<&[u32]> {
        let range = k::ah_index_get(&self.dir, self.data.len().try_into().unwrap(), id).unwrap();
        if range == u64::MAX {
            return None;
        }
        let start = (range >> 32) as usize;
        Some(&self.data[start..start + range as u32 as usize])
    }
    pub fn set(&mut self, id: u32, value: Option<&[u32]>) {
        loop {
            let need = k::ah_index_set(
                &mut self.dir,
                &mut self.data,
                id,
                value.unwrap_or_default(),
                value.is_none(),
            )
            .unwrap();
            assert_ne!(need, u64::MAX);
            if need == 0 {
                break;
            }
            self.dir
                .resize(self.dir.len().max((need >> 32) as usize), 0);
            self.data
                .resize(self.data.len().max(need as u32 as usize), 0);
        }
    }
}
