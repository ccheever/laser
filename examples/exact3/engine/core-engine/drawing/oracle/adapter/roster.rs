    fn clock(&self) -> [u64;12] {
        let mut words=[0;12];
        assert!(self.head.borrow_mut().load_stamps(0,&mut words).unwrap());
        words
    }

    fn keep_clock(&mut self, words:&[u64;12]) {
        assert!(self.head.get_mut().store_stamps(0,words).unwrap());
    }

    fn bind_drawers(plan:&Plan, drawers:&[&str]) -> dk::roster::host::Session {
        let ranks=super::draw_resources::NamePages::plan(plan);
        fn loan<'a>(ranks:&super::draw_resources::NamePages,names:impl Iterator<Item=&'a str>) -> (Vec<u8>,Vec<u32>) {
            let mut bytes=Vec::new();
            let ends=names.map(|name|{
                bytes.extend_from_slice(&ranks.rank(name).to_be_bytes());
                u32::try_from(bytes.len()).unwrap()
            }).collect();
            (bytes,ends)
        }
        let (pool,ends)=loan(&ranks,drawers.iter().copied());
        let (text,offsets)=loan(&ranks,plan.strings.iter());
        let mut owner=dk::roster::host::Session::new(1).unwrap();
        owner.create(0).unwrap();
        assert!(owner.roster_load(0,&pool,&ends,&text,&offsets).unwrap());
        owner
    }

    // The pinned Session API borrows a concrete BTreeSet<String>.
    // The Plan owns every string. Only the K selection survives return.
    fn drawer_loan(&mut self)->BTreeSet<String> {
        (0..self.drawers.roster_count(0).unwrap()).map(|i|{
            let id=self.drawers.roster_row(0,i).unwrap().checked_sub(1).unwrap();
            self.core.plan.str(exact_plan::StrId(id)).to_owned()
        }).collect()
    }
