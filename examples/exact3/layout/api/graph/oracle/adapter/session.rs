// Opaque Rust resources can only be accessed while their session is live.
// K owns ID assignment, reference counts, cache rows and the queue.
struct Graph {
    slots: Vec<u32>,
    rows: Vec<u64>,
    fifo: Vec<u64>,
    flags: Vec<u64>,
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
    fn publish(&mut self, mut f: Fragment, op: u32) -> FragmentId {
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
        f.overflow = rect(row[6], row[7]);
        f.baselines = Baselines {
            first: optional(row[13]),
            last: optional(row[14]),
        };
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
    fn service(&mut self, request: u64) -> Option<Box<dyn Steps>> {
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
                    g.complete(request, None, None, false);
                    return Some(items);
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
                    let next = (i + 1 < chunk.len()).then(|| g.bind(Release::Chunk(chunk, i + 1)));
                    self.dispatch(child, next);
                }
                _ => unreachable!(),
            },
        }
        None
    }
}
impl ReleaseQueue {
    pub fn is_empty(&self) -> bool {
        k::la_graph_queue(&mut self.0.store.borrow_mut().graph.fifo, 5, 0, 0, 0).unwrap() != 0
    }
    pub fn drain(&mut self, limit: usize) -> usize {
        for i in 0..limit {
            let steps = {
                let mut s = self.0.store.borrow_mut();
                let request = k::la_graph_queue(&mut s.graph.fifo, 0, 0, 0, 0).unwrap();
                if request == 0 {
                    return i;
                }
                s.graph.reserve(8);
                s.service(request)
            };
            if let Some(mut items) = steps {
                if items.step() {
                    self.0.queue(items);
                }
            }
        }
        limit
    }
}
