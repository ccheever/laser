impl Graph {
    fn containers(&self) -> Vec<NodeKey> {
        let mut keys = vec![0; self.columns.len() / 5];
        let used = k::la_graph_containers(&self.columns, &mut keys).unwrap();
        assert_ne!(used, u32::MAX);
        keys[..used as usize]
            .iter()
            .map(|w| NodeKey {
                index: *w as u32,
                generation: (w >> 32) as u32,
            })
            .collect()
    }
    fn columns_call(&mut self, args: &[u64], fresh: &[u32], old: &[u32]) -> u64 {
        k::la_graph_columns(
            &mut self.slots,
            &self.rows,
            &mut self.fifo,
            &mut self.columns,
            args,
            fresh,
            old,
        )
        .unwrap()
    }
    fn column(&mut self, node: NodeKey) -> Option<u32> {
        let handle = self.columns_call(&[0, key(node)], &[], &[]);
        (handle >> 32 != 0).then_some(handle as u32)
    }
    fn install(&mut self, node: NodeKey, record: Option<ColumnRecord>) -> bool {
        let old = self.column(node);
        let ids = |r: &ColumnRecord| r.ids().map(|id| id.0).collect::<Vec<_>>();
        let fresh = record.as_ref().map(&ids).unwrap_or_default();
        let held = old
            .map(|h| ids(self.records.get(&h).unwrap()))
            .unwrap_or_default();
        let mut args = [1, key(node), 0, 0, 0, 0, 0];
        let handle = record.as_ref().map(|_| self.handle());
        if let Some(r) = &record {
            args[2] = opt(handle);
            args[3] = key(r.node);
            args[4] = r.content.0 as u64;
            args[5] = xy(r.column_width, r.block_size);
            args[6] = u64::from(span_len(r.columns.len()));
            if self.columns_call(&[3, key(node)], &[], &[]) == u32::MAX as u64 {
                self.columns.resize(self.columns.len() * 2 + 5, 0);
            }
        }
        self.reserve(held.len() as u64);
        if self.columns_call(&args, &fresh, &held) == 0 {
            if let Some(h) = handle {
                self.recycle(h);
            }
            return false;
        }
        if let Some(h) = old {
            self.records.remove(&h);
            self.recycle(h);
        }
        if let Some(r) = record {
            self.records.insert(handle.unwrap(), Rc::new(r));
        }
        true
    }
    fn retire_column(&mut self, store: &Store) -> bool {
        let cursor = self.handle();
        self.reserve(1);
        let result = self.columns_call(&[2, cursor as u64], &[], &[]);
        if result == 0 {
            self.recycle(cursor);
            return false;
        }
        let record = Rc::unwrap_or_clone(self.records.remove(&(result as u32)).unwrap());
        self.recycle(result as u32);
        let steps = ColumnSteps {
            record,
            store: Rc::downgrade(store),
            cursor: [0; 2],
        };
        self.payloads
            .insert(cursor, Release::Items(Box::new(steps)));
        true
    }
}

struct ColumnSteps {
    record: ColumnRecord,
    store: alloc::rc::Weak<core::cell::RefCell<Storage>>,
    cursor: [u32; 2],
}
impl Steps for ColumnSteps {
    fn step(&mut self) -> bool {
        let column = self.cursor[0] as usize;
        let columns = &mut self.record.columns;
        let count = columns.get(column).map_or(0, |c| c.pieces.len());
        let action =
            k::la_graph_column_step(&mut self.cursor, span_len(columns.len()), span_len(count))
                .unwrap();
        let index = action as u32 as usize;
        let id = match action >> 32 {
            0 => return false,
            1 => columns[column].pieces[index].fragment,
            2 => {
                let retired = &mut columns[index];
                retired.pieces = Vec::new();
                retired.next = None;
                return true;
            }
            3 => self.record.content,
            _ => unreachable!(),
        };
        if let Some(store) = self.store.upgrade() {
            FragmentArena { store }.release(id);
        }
        true
    }
}
