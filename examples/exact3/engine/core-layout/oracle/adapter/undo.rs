#[derive(Default)]
struct Chunk {
    words: Vec<u32>,
    holds: Vec<Hold>,
    used: u32,
}

impl Chunk {
    fn transfer(
        &mut self,
        mode: u32,
        ordinal: u32,
        mut record: Row,
        hold: Hold,
    ) -> Option<DriverUndo> {
        if self.words.is_empty() {
            self.words.resize(512, 0);
        }
        let n = cl_abi::cl_undo_transfer(mode, self.used, ordinal, &mut self.words, &mut record)
            .unwrap();
        assert_ne!(n, 0);
        let i = ((n & 0x7fffffff) - 1) as usize;
        let retained = n >> 31 != 0;
        if mode == 1 {
            assert_eq!(hold.is_some(), retained);
            if retained {
                if self.holds.is_empty() {
                    self.holds.resize_with(64, || None);
                }
                assert!(self.holds[i].is_none());
                self.holds[i] = hold;
            }
            None
        } else {
            let old = if retained { self.holds[i].take() } else { None };
            Some(decode_record(record, old))
        }
    }

    fn retire(mut self) -> impl Iterator<Item = DriverUndo> {
        (0..self.used).map(move |i| self.transfer(3, i, [0; 8], None).unwrap())
    }
}

#[derive(Default)]
pub(super) struct UndoLog {
    full: Vec<Chunk>,
    last: Chunk,
}

impl UndoLog {
    fn cursor(&self, op: u32) -> (u32, [u32; 3]) {
        let mut result = [0; 3];
        let action = cl_abi::cl_undo_cursor(
            self.full.len().try_into().unwrap(),
            self.last.used,
            op,
            &mut result,
        )
        .unwrap();
        assert!(action < 4);
        (action, result)
    }

    pub(super) fn len(&self) -> usize {
        self.cursor(0).1[2] as usize
    }
    pub(super) fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub(super) fn push(&mut self, undo: DriverUndo) {
        let (action, next) = self.cursor(1);
        if action == 1 {
            self.full.push(core::mem::take(&mut self.last));
        }
        let (row, old) = encode_record(undo);
        self.last.transfer(1, 0, row, old);
        self.last.used = next[1];
    }

    pub(super) fn pop(&mut self) -> Option<DriverUndo> {
        let (action, next) = self.cursor(2);
        match action {
            3 => return None,
            2 => self.last = self.full.pop().unwrap(),
            _ => (),
        }
        let item = self.last.transfer(2, 0, [0; 8], None);
        self.last.used = next[1];
        item
    }

    pub(super) fn settle(&mut self) {
        match cl_abi::cl_undo_settle(
            self.full.len().try_into().unwrap(),
            self.last.used,
            self.full.capacity() as u64,
        )
        .unwrap()
        {
            0 => (),
            1 => self.full = Vec::new(),
            _ => debug_assert!(false),
        }
    }

    pub(super) fn retire(self, arena: &FragmentArena) {
        arena.retire_values(
            self.full
                .into_iter()
                .chain([self.last])
                .flat_map(Chunk::retire),
        );
    }
}
