pub(crate) struct Chains {
    directory: Vec<u32>,
    values: Vec<u32>,
    // Stock tests request &Vec rather than &[u32]. Only tests that
    // inspect a row allocate this temporary result in the current revision.
    #[cfg(test)]
    views: std::cell::OnceCell<Vec<std::cell::OnceCell<Vec<u32>>>>,
}
pub(crate) struct Subscribers(Vec<u32>);

impl Default for Chains {
    fn default() -> Self {
        Self {
            directory: vec![0],
            values: Vec::new(),
            #[cfg(test)]
            views: Default::default(),
        }
    }
}
impl Default for Subscribers {
    fn default() -> Self {
        Self(vec![0])
    }
}
impl Chains {
    #[cfg(test)]
    pub(crate) fn get(&self, id: &u32) -> Option<&Vec<u32>> {
        let span =
            k::ah_index_get(&self.directory, self.values.len().try_into().unwrap(), *id).unwrap();
        if span == u64::MAX {
            return None;
        }
        let at = (span >> 32) as usize;
        let n = span as u32 as usize;
        let cells = self.views.get_or_init(|| {
            (0..=self.values.len())
                .map(|_| Default::default())
                .collect()
        });
        let index = if n == 0 { self.values.len() } else { at };
        Some(cells[index].get_or_init(|| self.values[at..at + n].to_vec()))
    }
    pub fn is_empty(&self) -> bool {
        k::ah_index_count(&self.directory).unwrap() == 0
    }
}
impl std::ops::Index<&u32> for Chains {
    type Output = [u32];
    fn index(&self, id: &u32) -> &[u32] {
        let span =
            k::ah_index_get(&self.directory, self.values.len().try_into().unwrap(), *id).unwrap();
        assert_ne!(span, u64::MAX);
        let at = (span >> 32) as usize;
        &self.values[at..at + span as u32 as usize]
    }
}
impl Subscribers {
    pub fn is_empty(&self) -> bool {
        k::ah_index_count(&self.0).unwrap() == 0
    }
    fn members(&self, ancestor: u32) -> impl Iterator<Item = u32> + '_ {
        let span = k::ah_accent_members(&self.0, ancestor).unwrap();
        assert_ne!(span, u64::MAX);
        let at = 1 + 2 * (span >> 32) as usize;
        self.0[at..at + 2 * (span as u32 as usize)]
            .chunks_exact(2)
            .map(|p| p[1])
    }
}
impl DynamicColourState {
    pub(crate) fn clear_accent_text(&mut self) {
        #[cfg(test)]
        self.accent_text_nodes.views.take();
        assert!(k::ah_accent_reset(
            &mut self.accent_text_nodes.directory,
            &mut self.accent_ancestors.0
        )
        .unwrap());
    }
    pub(crate) fn remove_accent_text(&mut self, tid: u32) {
        self.change_chain(tid, None)
    }
    pub(crate) fn set_accent_text(&mut self, tid: u32, chain: Vec<u32>) {
        self.change_chain(tid, Some(&chain))
    }
    fn change_chain(&mut self, id: u32, chain: Option<&[u32]>) {
        let f = &mut self.accent_text_nodes;
        #[cfg(test)]
        f.views.take();
        let b = &mut self.accent_ancestors.0;
        loop {
            let mut size = [0; 3];
            match k::ah_accent_change(
                &mut f.directory,
                &mut f.values,
                b,
                &mut size,
                id,
                chain.unwrap_or_default(),
                chain.is_none(),
            )
            .unwrap()
            {
                1 => return,
                2 => {
                    f.directory
                        .resize(f.directory.len().max(size[0] as usize), 0);
                    f.values.resize(f.values.len().max(size[1] as usize), 0);
                    b.resize(b.len().max(size[2] as usize), 0);
                }
                _ => unreachable!(),
            }
        }
    }
}
