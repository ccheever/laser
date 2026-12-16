// The driver keeps a directory of opaque solver payloads. Select a
// position through the same K stack for normal, cold and TX frames.
#[derive(Default)]
pub(crate) struct FrameStack {
    depth: [u64; 1],
    issued: u64,
    payload: Vec<Option<ActiveFrame>>,
    pages: core::cell::RefCell<Vec<jobs_k::frame_page::host::Session>>,
}
impl FrameStack {
    // Absolute tokens are one-based. Each native owner holds up to
    // 4096 typed rows, independent of the total depth of the job.
    fn page(token: u64) -> usize { ((token - 1) >> 12) as usize }

    fn read(&self, pop: bool) -> ([u64; 15], [u64; 11]) {
        let mut row = [0; 15];
        let mut state = [0; 11];
        let token = self.depth[0];
        if token != 0 {
            let mut pages = self.pages.borrow_mut();
            assert_eq!(pages[Self::page(token)].la_jobs_read_frame(0, token, pop, &mut row, &mut state).unwrap(), 1);
        }
        (row, state)
    }

    fn resume(&mut self, token: u64, state: &[u64; 11]) {
        assert_eq!(self.pages.get_mut()[Self::page(token)].la_jobs_save_step(0, token, state).unwrap(), 1);
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.depth[0] == 0
    }
    pub(crate) fn top(&self) -> Option<usize> {
        jobs_k::ffi::la_jobs_top(&self.read(false).0, self.depth[0])
            .unwrap()
            .checked_sub(1)
            .map(|n| n as usize)
    }
    pub(crate) fn last(&self) -> Option<&ActiveFrame> {
        self.payload[self.top()?].as_ref()
    }
    pub(crate) fn last_mut(&mut self) -> Option<&mut ActiveFrame> {
        let slot = self.top()?;
        self.payload[slot].as_mut()
    }
    pub(crate) fn pop(&mut self) -> Option<ActiveFrame> {
        // Only consume the retained rows after the unwind has returned
        // a slot. A rejected call must leave the frame available to Drop.
        let mut next = self.depth;
        let slot =
            jobs_k::ffi::la_jobs_pop(&self.read(false).0, &mut next)
                .unwrap()
                .checked_sub(1)?;
        self.read(true);
        self.depth = next;
        self.payload[slot as usize].take()
    }
    pub(crate) fn push(&mut self, frame: ActiveFrame) {
        let (kind, space, epoch) = match frame.input {
            CacheInput::Box(kind, id, e) => (kind as u32, id.0, e.0),
            CacheInput::Intrinsic(i) => (2, 0, i.epoch.0),
        };
        let fixed = [
            frame.node.index,
            frame.node.generation,
            frame.solver_id as u32,
            kind,
            space,
        ];
        let mut record = [0u64; 15];
        let slot = loop {
            let token = jobs_k::ffi::la_jobs_push(
                &mut record,
                self.payload.len() as u64,
                crate::job::job_count(frame.shaping.len()),
                &mut self.depth,
                &fixed,
                epoch,
                frame.run_serial,
                frame.provisional.is_some(),
                frame.provisional.map_or(0, |p| p.0),
            )
            .unwrap();
            if let Some(i) = token.checked_sub(1) {
                break i as usize;
            }
            let size = jobs_k::ffi::la_jobs_stack_room(self.depth[0]).unwrap();
            assert_ne!(size, 0, "frame directory exhausted");
            self.payload.resize_with(size as usize, || None);
        };
        if let Some((node, solver, epoch, serial)) = frame.caller {
            record[10] = 1;
            record[11] = u64::from(node.index) | (u64::from(node.generation) << 32);
            record[12] = solver as u64;
            record[13] = epoch.0;
            record[14] = serial;
        }
        let pages = self.pages.get_mut();
        let index = Self::page(record[2]);
        if index == pages.len() {
            let mut page = jobs_k::frame_page::host::Session::new(1).unwrap();
            page.create(0).unwrap();
            pages.push(page);
        }
        assert_eq!(pages[index].la_jobs_save_frame(0, &record).unwrap(), 1);
        assert!(self.payload[slot].replace(frame).is_none());
    }
}

fn question_tag(q: &QuestionKind) -> u32 {
    match q {
        QuestionKind::Layout(_) => 0,
        QuestionKind::Measure(_) => 1,
        QuestionKind::Intrinsic(_) => 2,
    }
}
fn encode_answer(row: &mut [u64], answer: Option<Answer>, proof: Option<HeightProof>) {
    row[2] = proof.map_or(0, |p| p as u64 + 1);
    match answer {
        None => row[0] = 0,
        Some(Ok(FrameAnswer::Layout(id))) => {
            row[0] = 1;
            row[1] = id.0.into()
        }
        Some(Ok(FrameAnswer::Intrinsic(s))) => {
            row[0] = 2;
            row[3] = s.min_content.raw() as u32 as u64;
            row[4] = s.max_content.raw() as u32 as u64
        }
        Some(Err(_)) => row[0] = 3,
    }
}
fn decode_answer(row: &[u64], source: Option<Answer>) -> Option<Answer> {
    match row[0] {
        0 => None,
        1 => Some(Ok(FrameAnswer::Layout(FragmentId(row[1] as u32)))),
        2 => Some(Ok(FrameAnswer::Intrinsic(MinMaxSizes {
            min_content: LayoutUnit::from_raw(row[3] as i32),
            max_content: LayoutUnit::from_raw(row[4] as i32),
        }))),
        3 => source,
        _ => unreachable!(),
    }
}
fn publish_frame(
    parent: Option<&mut ActiveFrame>,
    input: CacheInput,
    answer: FrameAnswer,
    proof: Option<HeightProof>,
    revision: Option<EstimateRevision>,
) -> FrameAnswer {
    let prior = parent.as_ref().and_then(|f| f.provisional);
    let mut row = [0u64; 9];
    row[0] = prior.is_some().into();
    row[1] = prior.map_or(0, |p| p.0);
    row[2] = revision.is_some().into();
    row[3] = revision.map_or(0, |p| p.0);
    encode_answer(&mut row[4..], Some(Ok(answer)), proof);
    let kind = match input {
        CacheInput::Box(k, ..) => k as u32,
        CacheInput::Intrinsic(_) => 2,
    };
    assert!(
        jobs_k::ffi::la_jobs_finish_call(kind, &mut row).unwrap(),
        "answer publication rejected"
    );
    if let Some(p) = parent {
        p.provisional = (row[0] != 0).then_some(EstimateRevision(row[1]))
    }
    decode_answer(&row[4..], None).unwrap().unwrap()
}
