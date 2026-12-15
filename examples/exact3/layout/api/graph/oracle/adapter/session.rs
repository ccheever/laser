// Opaque Rust resources can only be accessed while their session is live.
// K owns ID assignment, reference counts, cache rows and the queue.
struct Graph {
    slots: Vec<u32>,
    rows: Vec<u64>,
    fifo: Vec<u64>,
    flags: Vec<u64>,
    columns: Vec<u64>,
    records: crate::pages::Pages<Rc<ColumnRecord>>,
    cursor: Vec<u32>,
    payloads: crate::pages::Pages<Release>,
}
impl Default for Graph {
    fn default() -> Self {
        let mut state = Self {
            slots: vec![0; 4],
            rows: vec![],
            fifo: vec![0; 9],
            flags: vec![],
            columns: vec![],
            records: Default::default(),
            cursor: vec![0; 10],
            payloads: Default::default(),
        };
        assert!(k::la_graph_init(&mut state.slots, &mut state.fifo).unwrap());
        state
    }
}
impl Graph {
    fn slot(&mut self, op: u32, id: FragmentId) -> u32 {
        k::la_graph_slot(&mut self.slots, &mut self.fifo, op, id.0).unwrap()
    }
    fn reserve(&mut self, n: u64) {
        if k::la_graph_queue(&mut self.fifo, 6, n, 0, 0).unwrap() == 0 {
            let mut next =
                vec![0; self.fifo.len() * 2 + usize::try_from(n).expect("queue capacity")];
            assert!(k::la_graph_grow_queue(&self.fifo, &mut next).unwrap());
            self.fifo = next;
        }
    }
    fn handle(&mut self) -> u32 {
        let mut handle = k::la_graph_handle(&mut self.cursor).unwrap();
        if handle == u32::MAX {
            self.cursor.resize(self.cursor.len() * 2, 0);
            handle = k::la_graph_handle(&mut self.cursor).unwrap();
        }
        assert_ne!(handle, u32::MAX);
        handle
    }
    fn recycle(&mut self, id: u32) {
        assert!(k::la_graph_recycle(&mut self.cursor, id).unwrap());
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
    fn grow_table(table: &mut Vec<u64>, stride: usize) {
        let capacity = table.len().saturating_sub(1) / stride;
        table.resize(1 + stride * (2 * capacity).max(8), 0);
        assert!(k::la_graph_reindex_rows(table, stride as u32).unwrap());
    }
    fn flag(&mut self, op: u32, node: NodeKey, generation: u64, slot: u8, value: bool) -> u32 {
        let mode = if op < 2 && !cfg!(debug_assertions) {
            op + 4
        } else {
            op
        };
        match k::la_graph_flags(
            &mut self.flags,
            mode,
            key(node),
            generation,
            slot.into(),
            value,
        )
        .unwrap()
        {
            4 => panic!("attempt to shift left with overflow"),
            5 => panic!("attempt to multiply with overflow"),
            result => result,
        }
    }
}
impl Storage {
    fn publish(&mut self, f: Fragment, op: u32) -> FragmentId {
        let g = &mut self.graph;
        let handle = if f.children.len() > INLINE_LIST_CAP {
            g.handle()
        } else {
            0
        };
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
        assert!(
            k::la_graph_dispatch(
                &mut g.slots,
                &g.rows,
                &mut g.fifo,
                id.0,
                opt(following),
                &inline
            )
            .unwrap()
        );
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
                    let next_index =
                        k::la_graph_chunk_next(span_len(i), span_len(chunk.len())).unwrap();
                    let next = (next_index != 0)
                        .then(|| g.bind(Release::Chunk(chunk, next_index as usize)));
                    self.dispatch(child, next);
                }
            },
        }
        // Items returned above stay bound across the callback.
        if tag >= 6 {
            self.graph.recycle(id);
        }
        None
    }
}
impl ReleaseQueue {
    pub fn is_empty(&self) -> bool {
        k::la_graph_next(&self.0.store.borrow().graph.fifo, 1).unwrap() == 0
    }
    pub fn drain(&mut self, limit: usize) -> usize {
        let mut spent = [0];
        loop {
            let steps = {
                let mut s = self.0.store.borrow_mut();
                let request = k::la_graph_request(&s.graph.fifo, &mut spent, limit as u64).unwrap();
                if request == 0 {
                    return spent[0] as usize;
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
                } else {
                    g.recycle(id);
                }
            }
        }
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

#[derive(Default)]
struct ChunkWalk {
    meta: Vec<u64>,
    pool: Vec<u64>,
}
impl ChunkWalk {
    fn first(&mut self, family: u64, slot: u32) -> bool {
        if self.meta.is_empty() {
            self.meta.resize(192, 0);
        }
        loop {
            let code =
                k::la_graph_first_chunk(&mut self.meta, &mut self.pool, family, slot).unwrap();
            let minimum = code as u32 as usize;
            match code >> 32 {
                0 => return code != 0,
                2 => self.meta.resize(minimum.max(self.meta.len() * 2), 0),
                3 => self.pool.resize(minimum.max(self.pool.len() * 2), 0),
                _ => panic!("cannot reserve a chunk directory"),
            }
        }
    }
}
