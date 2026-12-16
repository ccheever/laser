#[derive(Default)]
pub(crate) struct Open {
    count: [u32; 1],
    words: Vec<u32>,
}

impl Open {
    fn pairs(&self) -> &[u32] {
        let n = k::ah_modal_view(self.count[0], self.words.len().try_into().unwrap()).unwrap();
        &self.words[..n as usize]
    }
    pub fn is_empty(&self) -> bool {
        self.pairs().is_empty()
    }
    pub(crate) fn len(&self) -> usize {
        self.pairs().len() / 2
    }
    fn iter(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.pairs().chunks_exact(2).map(|p| (p[0], p[1]))
    }
    fn publish<'a>(&mut self, draft: &'a [u32], retired: u32) -> &'a [u32] {
        loop {
            let at = k::ah_modal_publish(&mut self.count, &mut self.words, draft, retired).unwrap();
            assert_ne!(at, u64::MAX);
            if at >> 32 == 0 {
                return &draft[at as usize..];
            }
            self.words.resize((at >> 32) as usize, 0);
        }
    }
}
