const PAGE: usize = 65536;

impl Snapshot {
    // All continuation owners share this one allocation with the head.
    // Publish only after every page and the compact table are sealed.
    fn stage(ctx: &TimeContext, mut meta: [u64; 4], key: &mut [u8],
             rows: &mut [u64], bytes: &mut [u8]) -> Result<Self, CoreFault> {
        if !key.is_empty() {
            return Self::new(meta, key, rows, bytes);
        }
        let split = ctx.locale.len() as u64;
        let span = split + 1 + ctx.time_zone.len() as u64;
        let count = k::cp_session_live_count(span).unwrap();
        if count == 0 { return Err(CoreFault::AllocationRefused); }
        let mut host = live_native::host::Session::new(count).map_err(|_| CoreFault::AllocationRefused)?;
        let mut src = chunks(ctx);
        let mut buf = Vec::with_capacity(PAGE);
        for part in 1..count {
            let width = k::cp_session_live_width(span, part).unwrap();
            buf.clear();
            buf.extend(src.by_ref().take(width as usize));
            host.create(part).map_err(|_| CoreFault::AllocationRefused)?;
            let mut page = [span, u64::from(part), split, 0];
            dispatch(Ok(host.send(part, 5, &mut [], &mut [], &mut buf, &mut page).unwrap()))?;
        }
        host.create(0).map_err(|_| CoreFault::AllocationRefused)?;
        meta[3] = span;
        dispatch(Ok(host.send(0, 7, rows, bytes, key, &mut meta).unwrap()))?;
        Ok(Self(alloc::rc::Rc::new(core::cell::RefCell::new(host))))
    }

    fn compare(&self, old: &SnapshotLoan, ctx: &TimeContext,
               state: &mut [u32; 2], tail: &mut [u8; 704]) -> Result<(), CoreFault> {
        let mut right = chunks(ctx);
        let mut a = Vec::with_capacity(PAGE);
        let mut b = Vec::with_capacity(PAGE);
        let mut pages = 1..k::cp_session_live_count(old.span).unwrap();
        let mut compact = Some(old.key.as_slice()).filter(|key| !key.is_empty());
        loop {
            let left = if let Some(key) = compact.take() {
                key
            } else if let Some(part) = pages.next() {
                a.resize(k::cp_session_live_width(old.span, part).unwrap() as usize, 0);
                let mut page = [old.span, u64::from(part), 0, 0];
                dispatch(Ok(self.0.borrow_mut().send(part, 6, &mut [], &mut [], &mut a, &mut page).unwrap()))?;
                &a
            } else {
                &[][..]
            };
            b.clear();
            b.extend(right.by_ref().take(PAGE));
            if left.is_empty() && b.is_empty() {
                return Ok(());
            }
            dispatch(k::cp_clocks_context_chunk(left, &b, state, tail))?;
        }
    }
}
