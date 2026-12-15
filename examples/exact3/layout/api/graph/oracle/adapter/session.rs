// Opaque Rust resources can only be accessed while their session is live.
// K owns ID assignment, reference counts, cache rows and the queue.
struct Graph {
    slots: Vec<u32>,
    rows: Vec<u64>,
    fifo: Vec<u64>,
    flags: Vec<u64>,
    columns: Vec<u64>,
    records: alloc::collections::BTreeMap<u32, Rc<ColumnRecord>>,
    cursor: u32,
    payloads: alloc::collections::BTreeMap<u32, Release>,
}
impl Default for Graph {
    fn default() -> Self {
        Self {
            slots: vec![0; 4],
            rows: vec![],
            fifo: vec![0; 9],
            flags: vec![],
            columns: vec![],
            records: Default::default(),
            cursor: 0,
            payloads: Default::default(),
        }
    }
}
impl Graph {
    fn slot(&mut self, op: u32, id: FragmentId) -> u32 {
        k::la_graph_slot(&mut self.slots, &mut self.fifo, op, id.0).unwrap()
    }
    fn reserve(&mut self, n: u64) {
        if k::la_graph_queue(&mut self.fifo, 6, n, 0, 0).unwrap() == 0 {
            let mut next = vec![0; self.fifo.len() * 2 + n as usize];
            assert!(k::la_graph_grow_queue(&self.fifo, &mut next).unwrap());
            self.fifo = next;
        }
    }
    fn handle(&mut self) -> u32 {
        let handle = self.cursor;
        self.cursor = self.cursor.checked_add(1).unwrap();
        handle
    }
    fn bind(&mut self, work: Release) -> u32 {
        let handle = self.handle();
        self.payloads.insert(handle, work);
        handle
    }
    fn push_back(&mut self, work: Release) {
        let tag = match &work {
            Release::Items(_) => 9,
            Release::Children(_) => 6,
            Release::Chunk(..) => 7,
            _ => unreachable!(),
        };
        self.reserve(1);
        let id = self.bind(work);
        assert_eq!(
            k::la_graph_queue(&mut self.fifo, 1, tag, id.into(), 0).unwrap(),
            1
        );
    }
    fn complete(&mut self, request: u64, a: Option<u32>, b: Option<u32>, directory: bool) {
        assert_eq!(
            k::la_graph_queue(
                &mut self.fifo,
                2 + directory as u32,
                request,
                opt(a),
                opt(b)
            )
            .unwrap(),
            1
        );
    }
    fn copy(&self, id: FragmentId) -> [u64; 26] {
        let mut row = [0; 26];
        assert!(
            k::la_graph_copy(&self.slots, &self.rows, id.0, &mut row).unwrap(),
            "unknown fragment"
        );
        row
    }
    fn flag(&mut self, op: u32, node: NodeKey, generation: u64, slot: u8, value: bool) -> u32 {
        k::la_graph_flags(
            &mut self.flags,
            op,
            key(node),
            generation,
            slot.into(),
            value,
        )
        .unwrap()
    }
}
impl Storage {
    fn publish(&mut self, f: Fragment, op: u32) -> FragmentId {
        let g = &mut self.graph;
        let handle = g.handle();
        let data = encode(&f, handle);
        let mut id = k::la_graph_publish(&mut g.slots, &mut g.rows, &data, &[], op).unwrap();
        if id == u32::MAX {
            let cap = (g.rows.len() / 26).max(4) * 2;
            g.rows.resize(cap * 26, 0);
            g.slots.resize(cap * 5 + 4, 0);
            g.slot(0, FragmentId(0));
            id = k::la_graph_publish(&mut g.slots, &mut g.rows, &data, &[], op).unwrap();
        }
        assert_ne!(id, u32::MAX, "fragment arena exhausted");
        let id = FragmentId(id);
        let row = g.copy(id);
        let f = decode(&row, f.children, f.out_of_flow);
        self.fragments.insert_fresh(id, (f, ()));
        id
    }
    fn dispatch(&mut self, id: FragmentId, following: Option<u32>) {
        let f = &self.fragments.get(&id).unwrap().0;
        let inline: Vec<_> = f
            .children
            .inline_slice()
            .unwrap_or_default()
            .iter()
            .map(|c| c.fragment.0)
            .collect();
        let g = &mut self.graph;
        let directory = hi(g.copy(id)[4]) as u32;
        assert!(k::la_graph_dispatch(
            &mut g.slots,
            &g.rows,
            &mut g.fifo,
            id.0,
            opt(following),
            &inline
        )
        .unwrap());
        if g.slot(1, id) == 0 {
            let (f, _) = self.fragments.remove(&id).unwrap();
            if f.children.len() > INLINE_LIST_CAP {
                g.payloads
                    .insert(directory, Release::Children(f.children.released()));
            }
        }
    }
    fn service(&mut self, request: u64) -> Option<(u32, Box<dyn Steps>)> {
        let id = request as u32;
        let tag = request >> 32;
        let g = &mut self.graph;
        match tag {
            1 => self.dispatch(FragmentId(id), None),
            2 => {
                let (e, b) = self.spaces.release_edges(SpaceId(id));
                g.complete(request, e.map(|e| e.0), b.map(|b| b.0), false);
            }
            3 => {
                self.exclusions.release(ExclusionSpaceId(id));
                g.complete(request, None, None, false);
            }
            4 => {
                self.breaks.release(id);
                g.complete(request, None, None, false);
            }
            5 => {
                let steps = self.lines.as_mut().unwrap().release(id);
                let next = steps.map(|v| g.bind(Release::Items(v)));
                g.complete(request, next, None, false);
            }
            _ => match g.payloads.remove(&id).unwrap() {
                Release::Items(items) => {
                    assert_eq!(
                        k::la_graph_queue(&mut g.fifo, 8, 0, 0, 0).unwrap(),
                        opt(Some(id))
                    );
                    return Some((id, items));
                }
                Release::Directory(mut dir) => {
                    dir.pop();
                    let next = (!dir.is_empty()).then(|| g.bind(Release::Directory(dir)));
                    g.complete(request, next, None, false);
                }
                Release::Children(mut list) => {
                    let chunk = list
                        .take_last_chunk()
                        .filter(|c| c.release())
                        .map(|c| g.bind(Release::Chunk(c, 0)));
                    let directory = list.is_empty();
                    let next = if directory {
                        list.take_directory()
                            .filter(|d| !d.is_empty())
                            .map(|d| g.bind(Release::Directory(d)))
                    } else {
                        Some(g.bind(Release::Children(list)))
                    };
                    g.complete(request, chunk, next, directory);
                }
                Release::Chunk(chunk, i) => {
                    let child = chunk[i].fragment;
                    let next_index = k::la_graph_chunk_next(i as u32, chunk.len() as u32).unwrap();
                    let next = (next_index != 0)
                        .then(|| g.bind(Release::Chunk(chunk, next_index as usize)));
                    self.dispatch(child, next);
                }
            },
        }
        None
    }
}
impl ReleaseQueue {
    pub fn is_empty(&self) -> bool {
        k::la_graph_next(&self.0.store.borrow().graph.fifo, 1).unwrap() == 0
    }
    pub fn drain(&mut self, limit: usize) -> usize {
        for i in 0..limit {
            let steps = {
                let mut s = self.0.store.borrow_mut();
                let request = k::la_graph_next(&s.graph.fifo, (limit - i) as u64).unwrap();
                if request == 0 {
                    return i;
                }
                s.graph.reserve(8);
                s.service(request)
            };
            if let Some((id, mut items)) = steps {
                let more = items.step();
                let mut s = self.0.store.borrow_mut();
                let g = &mut s.graph;
                g.reserve(1);
                assert_eq!(
                    k::la_graph_queue(&mut g.fifo, 9, id as u64, more as u64, 0).unwrap(),
                    1
                );
                if more {
                    g.payloads.insert(id, Release::Items(items));
                }
            }
        }
        limit
    }
}

impl Storage {
    fn acquire(&mut self, space: SpaceId, transferred: bool, fragment: Option<&Fragment>) {
        let v = self.spaces.get(space).expect("unknown space");
        let args = [
            space.0 as u64,
            transferred as u64,
            opt(v.exclusions.map(|id| id.0)),
            opt(v.incoming_break.map(|id| id.0)),
            opt(fragment.and_then(|f| f.exclusions_out).map(|id| id.0)),
            opt(fragment.and_then(|f| f.lines).map(|id| id.0)),
            opt(fragment.and_then(|f| f.break_token).map(|id| id.0)),
        ];
        let mut holds = [0; 6];
        let n = k::la_graph_acquire(&args, &mut holds).unwrap();
        for word in &holds[..n as usize] {
            let id = *word as u32;
            match word >> 32 {
                2 => {
                    self.spaces.retain(SpaceId(id));
                }
                3 => {
                    self.exclusions.retain(ExclusionSpaceId(id));
                }
                4 => {
                    self.breaks.retain(id);
                }
                5 => self.lines.as_mut().unwrap().retain(id),
                _ => unreachable!(),
            }
        }
    }
}
