// The guard outlives the borrowed projection on both return and unwind.
pub(crate) struct ViewsProofClaims {
    session: crate::snapshot::host::Session,
    live: Vec<u64>,
    scope_len: usize,
    event_len: usize,
}

impl ViewsProofClaims {
    fn new(slots: usize) -> Self {
        let mut session = crate::snapshot::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        Self {
            session,
            live: vec![0; slots * 10],
            scope_len: 0,
            event_len: 0,
        }
    }

    fn project(&mut self, value: &Erased, token: &mut u64) -> Erased {
        use crate::views_word::Token;
        let Some(source) = (&**value as &dyn Any).downcast_ref::<Buffer<Token>>() else {
            // Game-defined clones can panic, capture state or own other storage.
            return value.boxed();
        };
        let Some(word) = source.0.as_ref() else {
            return value.empty();
        };
        let snapshot = &mut self.session;
        let mut result = [0; 3];
        let code = snapshot
            .acquire(
                0,
                <Token as crate::Component>::ID,
                u64::from(word.0),
                0,
                &mut result,
            )
            .unwrap();
        assert_eq!(code, 1, "proof acquisition failed");
        *token = result[2];
        boxed(Token(result[0] as u32))
    }

    fn row(&mut self, slot: Option<usize>, row: &Row) -> Row {
        let (mut current, mut prior) = (0, 0);
        let value = self.project(&row.value, &mut current);
        let before = row.before.as_ref().map(|v| self.project(v, &mut prior));
        if let Some(i) = slot.filter(|_| current != 0) {
            let item = &mut self.live[i * 10..][..10];
            item[4] = row.born;
            item[5] = row.changed;
            item[7] = current;
            item[8] = prior;
            item[9] = u64::from(prior != 0);
        }
        Row {
            value,
            before,
            born: row.born,
            changed: row.changed,
            scope: row.scope,
        }
    }
    pub(crate) fn capture(&mut self, scopes: &[u64], breaks: &[crate::Entity]) {
        let events: Vec<u64> = breaks
            .iter()
            .map(|e| (u64::from(e.index) << 32) | u64::from(e.generation))
            .collect();
        let snapshot = &mut self.session;
        assert_eq!(
            snapshot.capture(0, &self.live, scopes, &events).unwrap(),
            1,
            "proof capture"
        );
        self.scope_len = scopes.len();
        self.event_len = events.len();
        self.live.fill(0);
    }

    pub(crate) fn resume(
        &mut self,
        looks: &mut Looks,
        scopes: &mut crate::present::Scopes,
    ) -> Vec<crate::Entity> {
        use crate::views_word::Token;
        let mut words = vec![0; self.scope_len];
        let mut events = vec![0; self.event_len];
        let mut header = [0; 2];
        let snapshot = &mut self.session;
        let mut pages = words.chunks_mut(1024).peekable();
        while let Some(page) = pages.next() {
            let done = snapshot
                .resume(0, page, &mut events, &mut header, &mut self.live)
                .unwrap();
            assert_eq!(
                done,
                if pages.peek().is_none() { 1 } else { 2 },
                "proof cursor"
            );
        }
        scopes.views_restore(&words, header);
        for (i, item) in self.live.chunks_exact(10).enumerate() {
            if item[4] == 0 {
                continue;
            }
            let row = looks.rows.at_mut(i);
            row.value = boxed(Token(item[7] as u32));
            if item[9] != 0 {
                row.before = Some(boxed(Token(item[8] as u32)));
            }
        }
        events
            .into_iter()
            .map(|word| crate::Entity {
                index: (word >> 32) as u32,
                generation: word as u32,
            })
            .collect()
    }
}

impl Drop for ViewsProofClaims {
    fn drop(&mut self) {
        let snapshot = &mut self.session;
        let status = snapshot.retire(0);
        // Only plain scalar lifetimes are registered in this adapter.
        // An open producer may already be unwinding.
        if !std::thread::panicking() {
            assert_eq!(status.unwrap(), 1, "proof retirement failed");
        }
    }
}
