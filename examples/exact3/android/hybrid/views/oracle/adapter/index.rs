use crate::ah_k as k;

impl Live {
    pub fn is_empty(&self) -> bool {
        k::ah_path_live(&self.0).unwrap() == 0
    }

    #[cfg(test)]
    pub fn iter(&self) -> std::slice::Iter<'_, u32> {
        let count = k::ah_path_live(&self.0).unwrap() as usize;
        self.0[1..1 + count].iter()
    }
}

pub struct Flags {
    dir: Vec<u32>,
    data: Vec<u32>,
}

impl Default for Flags {
    fn default() -> Self {
        let mut flags = Self {
            dir: vec![u32::MAX],
            data: Vec::new(),
        };
        flags.clear();
        flags
    }
}

impl Flags {
    pub fn clear(&mut self) {
        assert!(k::ah_path_reset(&mut self.dir).unwrap())
    }
    pub fn is_empty(&self) -> bool {
        k::ah_index_count(&self.dir).unwrap() == 0
    }
    pub fn publish(&mut self, ids: &[u32], marks: &[u32]) {
        loop {
            let need = k::ah_path_publish(&mut self.dir, &mut self.data, ids, marks).unwrap();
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

pub fn mark(flags: &Flags, id: u32) -> u32 {
    k::ah_path_mark(&flags.dir, &flags.data, id).unwrap()
}

pub fn index(live: &Live, flags: &Flags, mut events: Vec<u32>) -> (Vec<u32>, Vec<u32>) {
    let n = k::ah_index_count(&flags.dir).unwrap();
    assert_ne!(n, u32::MAX);
    for rank in 0..n {
        events.push(
            k::ah_index_key(&flags.dir, rank)
                .unwrap()
                .try_into()
                .unwrap(),
        );
    }
    node_index(live, &events)
}

#[cfg(test)]
impl std::ops::Index<&u32> for Flags {
    type Output = (bool, bool);
    fn index(&self, id: &u32) -> &Self::Output {
        match mark(self, *id) {
            4 => &(false, false),
            5 => &(true, false),
            6 => &(false, true),
            7 => &(true, true),
            _ => panic!("missing flag row"),
        }
    }
}

#[cfg(test)]
pub fn has(live: &Live, id: u32) -> bool {
    live.contains(id)
}
