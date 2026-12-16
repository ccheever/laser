// Execute the original Store loop with deterministic list and pose replies.
// The integration pass supplies real lists, callbacks, GPU, and poses.
mod requests {
    use super::row;
    struct Poses;
    impl Poses {
        fn now(&self) -> usize { 0 }
    }
    enum RenderFault { CullCurrentCellOnly }
    struct ScopeKey(());
    struct Row { scope: (), record: Record }
    struct Record { sort: u64, pose: u32 }
    impl Row {
        fn entry(&self, i: u32) -> (u32, u64) { (i, self.record.sort) }
    }
    struct Rows([((), u32); 4]);
    impl Rows {
        fn get(&self, _: ScopeKey) -> Option<&Self> { Some(self) }
        fn get_mut(&mut self, _: ScopeKey) -> Option<&mut Self> { Some(self) }
        fn bucket(&self, entry: &(u32, u64)) -> (u32, &[((), u32)]) {
            (entry.0, std::slice::from_ref(&self.0[entry.0 as usize]))
        }
        fn rekey(&mut self, before: (u32,u64), sort: u64, _: &mut (), table: &mut Table,
                 _: &mut (), _: bool) -> u64 {
            table.boxes.trace.extend([2, before.0, sort as u32, (sort >> 32) as u32]);
            u64::from(before.0 + 1) * 4
        }
    }
    #[derive(Default)]
    struct Boxes { trace: Vec<u32>, ids: Vec<u32> }
    impl Boxes {
        fn touch(&mut self, id:u32, _: Option<u32>) {
            self.trace.extend([3,id]);
            self.ids.push(id);
        }
        fn drain(&mut self) -> Vec<u32> {
            self.trace.push(4);
            std::mem::take(&mut self.ids)
        }
        fn clean(&mut self, id:u32) -> Option<u32> {
            self.trace.extend([5,id]);
            (id!=7).then_some(id)
        }
        fn refit(&mut self, id:u32, _: &[((),u32)], _:impl FnMut(u32)) {
            self.trace.extend([6,id]);
        }
        fn reuse(&mut self, _:Vec<u32>) {}
    }
    #[derive(Default)]
    struct Table { boxes: Boxes, changed:Vec<u32>, fitted:[();4], rekey:u32 }
    impl Table {
        fn spatial_mut(&mut self) -> Option<&mut Self> { Some(self) }
        fn settled(&mut self, _: usize) {}
        fn dequeue(&mut self, i:u32) { self.boxes.trace.extend([1,i]); }
        fn evaluate(&mut self, i:u32, _:u32, _: &Poses, _:bool) -> u32 {
            if self.rekey & (1<<i)!=0 { i } else { u32::MAX }
        }
    }
    struct Store {
        revision:u64, seams:Option<Table>, rows:Vec<Option<Row>>,
        lists: Rows, chunks:(), order:(),
    }
    impl Store {
        fn seeded(&self, _:RenderFault) -> bool { false }
        // INSERT SYNC
    }

    pub fn cases() {
        for live in 0..16u32 {
            for rekey in [0, 5, 10, 15] {
                for count in [0, 1, 4] {
                    let mut table = Table { rekey, ..Default::default() };
                    table.changed.extend((0..count).rev());
                    table.boxes.ids.push(7);
                    let mut store = Store {
                        revision:u64::MAX, seams:Some(table),
                        rows:(0..4).map(|i| (live & 1<<i != 0).then_some(Row {
                            scope:(),record:Record { sort:0x12345678ffffffff,pose:i },
                        })).collect(),
                        lists:Rows(std::array::from_fn(|i| ((),i as u32))), chunks:(),order:(),
                    };
                    let (bytes, writes) = store.sync_spatial(&Poses);
                    let mut result = vec![live,rekey,count,bytes as u32,writes as u32,
                                          store.revision as u32,(store.revision>>32) as u32];
                    result.extend(store.seams.unwrap().boxes.trace);
                    row("sync",result);
                }
            }
        }
    }
}
