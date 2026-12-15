pub(crate) struct Walk {
    root: Ref,
    state: [u32; 4],
    path: [u32; 99],
    pins: Vec<Rc<Decoded>>,
}

impl Walk {
    pub(crate) fn new(root: Ref) -> Self {
        Self {
            root,
            state: [0, 0, 0, u32::MAX],
            path: [0; 99],
            pins: Vec::new(),
        }
    }
    pub(crate) fn next(
        &mut self,
        pages: &mut impl Pages,
        bound: Bound<&[u8]>,
        reverse: bool,
    ) -> Result<Option<Part>, Refusal> {
        Ok(self.drive(pages, bound, reverse, None, None)?.0)
    }
    fn drive(
        &mut self,
        pages: &mut impl Pages,
        bound: Bound<&[u8]>,
        reverse: bool,
        mut listed: Option<&mut Vec<Ref>>,
        moving: Option<u32>,
    ) -> Result<(Option<Part>, bool), Refusal> {
        let mut reply = (0, 0, 0, false);
        let only_pages = listed.is_some() || moving.is_some();
        loop {
            let op = k::sw_tree_walk(
                &mut self.state,
                &mut self.path,
                reply.0,
                reply.1,
                reply.2,
                reverse,
                only_pages,
                reply.3,
            )
            .unwrap();
            let index = self.state[2] as usize;
            let at = match op {
                0 => return Ok((None, false)),
                1 => self.root,
                2 => {
                    let Node::Inner(children) = &self.pins.last().unwrap().node else {
                        unreachable!()
                    };
                    children[index].at
                }
                3 => {
                    let Node::Leaf(parts) = &self.pins.last().unwrap().node else {
                        unreachable!()
                    };
                    return Ok((Some(parts[index].clone()), false));
                }
                4 => {
                    self.pins.pop();
                    continue;
                }
                5 => return Err(damage("a part table child has an invalid level")),
                6 => return Ok((None, true)),
                _ => unreachable!(),
            };
            if let Some(output) = listed.as_mut() {
                output.push(at);
            }
            if let Some(file) = moving {
                if k::sw_tree_visit_file(file.into(), at.file).unwrap() == 1 {
                    reply.3 = true;
                    continue;
                }
            }
            let page = pages.checked(at)?;
            let (n, start) = match &page.node {
                Node::Leaf(parts) => (parts.len(), starting_part(parts, bound, reverse)),
                Node::Inner(children) => (children.len(), starting_child(children, bound, reverse)),
            };
            reply = (page.level.into(), n as u32, start as u32, false);
            self.pins.push(page);
        }
    }
}

fn visit_groups<'k>(
    children: Option<&[Child]>,
    parts: &[Part],
    keys: &mut [(&'k [u8], usize)],
    mut visit: impl FnMut(usize, &mut [(&'k [u8], usize)]) -> Result<(), Refusal>,
) -> Result<(), Refusal> {
    let mut c = [0; 5];
    let entries = children.map_or(parts.len(), |list| list.len());
    let mut reply = 0;
    loop {
        let op = k::sw_tree_group(
            &mut c,
            children.is_some(),
            entries as u32,
            keys.len() as u32,
            reply,
        )
        .unwrap();
        let start = c[1] as usize;
        let index = c[2] as usize;
        reply = match op {
            0 => return Ok(()),
            1 => match children {
                Some(list) => search(entries, keys[start].0, true, |i| &list[i].key),
                None => search(entries, keys[start].0, false, |i| &parts[i].last),
            },
            2 => search(
                keys.len() - start,
                &children.unwrap()[index].key,
                false,
                |i| keys[start + i].0,
            ),
            3 => search(keys.len() - start, &parts[index].first, false, |i| {
                keys[start + i].0
            }),
            4 => search(keys.len() - start, &parts[index].last, true, |i| {
                keys[start + i].0
            }),
            5 => {
                visit(index, &mut keys[c[3] as usize..c[4] as usize])?;
                0
            }
            _ => unreachable!(),
        } as u32;
    }
}

impl<P: Pages> Table<P> {
    fn find(&mut self, root: Ref, key: &[u8]) -> Result<Option<Part>, Refusal> {
        let mut at = root;
        let mut expected = None;
        let mut c = [0; 4];
        #[cfg(any(test, feature = "observe"))]
        let (scan, boundary) = (
            self.seed == Seed::ScanLeaves,
            self.seed == Seed::NextAtBoundary,
        );
        #[cfg(not(any(test, feature = "observe")))]
        let (scan, boundary) = (false, false);
        loop {
            let page = self.checked_level(at, expected)?;
            let inclusive =
                k::sw_tree_before(matches!(page.node, Node::Inner(_)), boundary).unwrap();
            let below = match &page.node {
                Node::Inner(list) => search(list.len(), key, inclusive, |i| &list[i].key),
                Node::Leaf(list) => search(list.len(), key, inclusive, |i| &list[i].first),
            };
            loop {
                let op = k::sw_tree_lookup(&mut c, page.level.into(), below as u32, scan).unwrap();
                let i = c[0] as usize;
                match op {
                    0 => return Ok(None),
                    1 => {
                        let Node::Leaf(parts) = &page.node else {
                            unreachable!()
                        };
                        return Ok(parts
                            .get(i)
                            .filter(|p| k::sw_table_covers(key, &p.last).unwrap())
                            .cloned());
                    }
                    2 | 3 => {
                        let Node::Inner(children) = &page.node else {
                            unreachable!()
                        };
                        expected = Some(c[1] as u8);
                        at = children[i].at;
                        if op == 3 {
                            break;
                        }
                        self.checked_level(at, expected)?;
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
}

fn merge_leaf(parts: &[Part], remove: &[Vec<u8>], insert: &[Part]) -> Result<Vec<Part>, Refusal> {
    let mut c = [0; 5];
    let mut result = Vec::new();
    loop {
        let old = parts.get(c[0] as usize).map_or(&[][..], |p| &p.first);
        let drop_key = remove.get(c[1] as usize).map_or(&[][..], |p| p.as_slice());
        let next = insert.get(c[2] as usize).map_or(&[][..], |p| &p.first);
        match k::sw_tree_leaf(
            &mut c,
            parts.len() as u32,
            remove.len() as u32,
            insert.len() as u32,
            old,
            drop_key,
            next,
        )
        .unwrap()
        {
            0 => return Ok(result),
            1 => continue,
            2 => result.push(parts[c[4] as usize].clone()),
            3 => result.push(insert[c[4] as usize].clone()),
            4 => {
                return Err(damage(
                    "a part table edit removes a part the table does not list",
                ))
            }
            _ => unreachable!(),
        }
    }
}

impl Decoded {
    fn width(&self) -> u32 {
        (match &self.node {
            Node::Leaf(p) => p.len(),
            Node::Inner(c) => c.len(),
        }) as u32
    }
    fn children(&self) -> &[Child] {
        match &self.node {
            Node::Inner(c) => c,
            _ => unreachable!(),
        }
    }
    fn leaf(&self) -> &[Part] {
        match &self.node {
            Node::Leaf(p) => p,
            _ => unreachable!(),
        }
    }
}

impl<P: Pages> Table<P> {
    fn edit_pages(
        &mut self,
        root: Ref,
        expected: Option<u8>,
        remove: &[Vec<u8>],
        insert: &[Part],
    ) -> Result<(u8, Vec<Child>), Refusal> {
        let mut s = [0; 8];
        let mut stack = [0; 429];
        let mut pins: Vec<Rc<Decoded>> = Vec::new();
        let mut outputs: Vec<Vec<Child>> = vec![Vec::new()];
        let (mut level, mut width, mut reaches) = (0, 0, false);
        let mut finished = 0;
        #[cfg(any(test, feature = "observe"))]
        let whole = self.seed == Seed::WholeTable;
        #[cfg(not(any(test, feature = "observe")))]
        let whole = false;
        loop {
            let (fence, drop_key, new) = if s[0] == 13 {
                (
                    pins.last()
                        .unwrap()
                        .children()
                        .get(s[2] as usize + 1)
                        .map_or(&[][..], |c| &c.key[..]),
                    remove.get(s[3] as usize).map_or(&[][..], |k| &k[..]),
                    insert.get(s[5] as usize).map_or(&[][..], |p| &p.first[..]),
                )
            } else {
                (&[][..], &[][..], &[][..])
            };
            let op = k::sw_tree_frames(
                &mut s,
                &mut stack,
                true,
                remove.len() as u32,
                insert.len() as u32,
                expected.map_or(u32::MAX, u32::from),
                level,
                width,
                0,
                fence,
                drop_key,
                new,
                reaches,
                whole,
            )
            .unwrap();
            let index = s[2] as usize;
            match op {
                0 => return Ok((finished, outputs.pop().unwrap())),
                1 | 2 => {
                    let at = if op == 1 {
                        root
                    } else {
                        pins.last().unwrap().children()[index].at
                    };
                    let page = self.pages.checked(at)?;
                    level = page.level.into();
                    width = page.width();
                    pins.push(page);
                    outputs.push(Vec::new());
                }
                3 | 4 => {
                    let page = pins.pop().unwrap();
                    finished = page.level;
                    let children = outputs.pop().unwrap();
                    let mut pages = if op == 3 {
                        self.inner(finished, children)?
                    } else {
                        self.leaves(merge_leaf(
                            page.leaf(),
                            &remove[s[3] as usize..s[4] as usize],
                            &insert[s[5] as usize..s[6] as usize],
                        )?)?
                    };
                    outputs.last_mut().unwrap().append(&mut pages);
                }
                5 => return Err(damage("a part table child has an invalid level")),
                11 => {
                    reaches =
                        self.reaches(pins.last().unwrap().children()[index].at, Some(s[7] as u8))?
                }
                12 => outputs
                    .last_mut()
                    .unwrap()
                    .push(pins.last().unwrap().children()[index].clone()),
                13 => (),
                _ => unreachable!(),
            }
        }
    }

    fn visit_pages<'k>(
        &mut self,
        root: Ref,
        expected: Option<u8>,
        keys: &mut [(&'k [u8], usize)],
        visit: &mut impl FnMut(&mut P, &Part, &mut [(&'k [u8], usize)]) -> Result<(), Refusal>,
    ) -> Result<(), Refusal> {
        let mut s = [0; 8];
        let mut stack = [0; 429];
        let mut pins: Vec<Rc<Decoded>> = Vec::new();
        let (mut level, mut width, mut reply) = (0, 0, 0);
        loop {
            let op = k::sw_tree_frames(
                &mut s,
                &mut stack,
                false,
                keys.len() as u32,
                0,
                expected.map_or(u32::MAX, u32::from),
                level,
                width,
                reply,
                &[],
                &[],
                &[],
                false,
                false,
            )
            .unwrap();
            let index = s[2] as usize;
            let (lo, hi) = (s[3] as usize, s[4] as usize);
            let page = pins.last();
            reply = match op {
                0 => return Ok(()),
                1 | 2 => {
                    let at = if op == 1 {
                        root
                    } else {
                        page.unwrap().children()[index].at
                    };
                    let page = self.pages.checked(at)?;
                    level = page.level.into();
                    width = page.width();
                    pins.push(page);
                    0
                }
                3 => {
                    pins.pop();
                    0
                }
                5 => return Err(damage("a part table child has an invalid level")),
                6 => match &page.unwrap().node {
                    Node::Inner(list) => search(list.len(), keys[lo].0, true, |i| &list[i].key),
                    Node::Leaf(parts) => search(parts.len(), keys[lo].0, false, |i| &parts[i].last),
                },
                7 => search(hi - lo, &page.unwrap().children()[index].key, false, |i| {
                    keys[lo + i].0
                }),
                8 => search(hi - lo, &page.unwrap().leaf()[index].first, false, |i| {
                    keys[lo + i].0
                }),
                9 => search(hi - lo, &page.unwrap().leaf()[index].last, true, |i| {
                    keys[lo + i].0
                }),
                10 => {
                    visit(
                        &mut self.pages,
                        &page.unwrap().leaf()[index],
                        &mut keys[lo..hi],
                    )?;
                    0
                }
                _ => unreachable!(),
            } as u32;
        }
    }
}
