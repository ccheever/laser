#[derive(Default)]
pub(crate) struct Tree {
    pub(super) state: [u64; 8],
    pub(crate) index_at: u64,
    pub(crate) wide: Option<Rc<Wide>>,
    leaves: Vec<u8>,
    above: Vec<u8>,
    below: Vec<u8>,
    root: Vec<u8>,
}

impl Tree {
    pub(super) fn push(&mut self, first: &[u8], offset: u64, length: usize, filter: &[u8]) {
        #[cfg(test)]
        let _part = crate::checks::span(crate::checks::Part::Index);
        loop {
            let at = self.leaves.len();
            match k::sw_build_room(
                &self.state,
                at as u32,
                first.len() as u32,
                filter.len() as u32,
            )
            .unwrap()
            {
                u32::MAX => panic!("run index exceeds the addressable slice"),
                0 => self.seal(None),
                n => {
                    self.leaves.resize(n as usize, 0);
                    assert_ne!(
                        k::sw_build_put(
                            &mut self.leaves[at..],
                            first,
                            filter,
                            offset,
                            length as u32
                        )
                        .unwrap(),
                        0
                    );
                    return;
                }
            }
        }
    }

    fn seal(&mut self, upper: Option<(&mut Vec<u8>, u64)>) {
        let start = self.state[0] as usize;
        let (page, at, offset, leaf) = match upper {
            Some((v, o)) => (v, 0, o, false),
            None => (&mut self.leaves, start, 0, true),
        };
        let payload = &page[at..];
        let sum = checksum_by(self.wide.as_deref(), payload);
        let mut descriptor = [0; UPPER + MAX_KEY_BYTES];
        let n =
            k::sw_build_seal(&mut self.state, payload, sum, leaf, offset, &mut descriptor).unwrap();
        assert_ne!(n, 0);
        self.above.extend_from_slice(&descriptor[..n as usize]);
        self.root.clear();
        self.root.extend_from_slice(payload);
        page.resize(page.len() + CHECKSUM, 0);
        assert!(k::sw_build_sum(page, sum).unwrap());
    }

    pub(crate) fn page(&mut self, offset: u64) -> Option<Vec<u8>> {
        #[cfg(test)]
        let _part = crate::checks::span(crate::checks::Part::Index);
        let mut sealed = false;
        loop {
            let op = k::sw_build_level(
                &mut self.state,
                offset,
                self.leaves.len() as u32,
                self.below.len() as u32,
                sealed,
            )
            .unwrap();
            match op {
                0 => return None,
                1 => {
                    self.seal(None);
                    sealed = true;
                }
                2 | 3 => {
                    self.below = std::mem::take(&mut self.above);
                    if op == 2 {
                        self.index_at = self.state[1];
                        return Some(std::mem::take(&mut self.leaves));
                    }
                }
                4 => {
                    let mut page = vec![0; BLOCK_BYTES];
                    let n = k::sw_build_page(&mut self.state, &self.below, &mut page).unwrap();
                    if n == 0 {
                        return None;
                    }
                    page.truncate(n as usize);
                    self.seal(Some((&mut page, offset)));
                    return Some(page);
                }
                _ => unreachable!(),
            }
        }
    }

    pub(crate) fn footer(
        &self,
        end: u64,
        (rows, deletes): (u64, u64),
        max_key: usize,
        last: u64,
    ) -> Option<(Vec<u8>, u32)> {
        let mut dst = vec![0; FOOTER];
        if !k::sw_build_footer(
            &self.state,
            &self.below,
            end,
            rows,
            deletes,
            max_key as u64,
            last,
            &mut dst,
        )
        .unwrap()
        {
            return None;
        }
        let sum = u32_at(&dst, 36)?;
        Some((dst, sum))
    }

    pub(crate) fn run(&self, file: File, shape: (usize, u64, u64, u64), cache: usize) -> Run {
        let root = Page {
            entries: Rc::from(&self.root[..]),
            offset: k::sw_build_root(file.length, self.root.len() as u32).unwrap(),
            level: self.state[7] as usize,
        };
        Run::new(file, shape, self.state[1], root, cache)
    }
}
