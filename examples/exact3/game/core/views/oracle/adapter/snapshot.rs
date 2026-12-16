// No ABI loan spans a page boundary. Keep fixed-width records together
// even while constructing the dependency and group projections.
const PROOF_PAGE: usize = 64;
#[derive(Default)]
pub(crate) struct ViewsRecords<const N: usize>(Vec<Vec<[u64; N]>>);
impl<const N: usize> ViewsRecords<N> {
    pub(crate) fn push(&mut self, row: [u64; N]) -> usize {
        let index = self.len();
        if index % PROOF_PAGE == 0 {
            self.0.push(Vec::with_capacity(PROOF_PAGE));
        }
        self.0.last_mut().unwrap().push(row);
        index
    }
    fn len(&self) -> usize {
        self.0
            .last()
            .map_or(0, |p| (self.0.len() - 1) * PROOF_PAGE + p.len())
    }
    pub(crate) fn at_mut(&mut self, i: usize) -> &mut [u64; N] {
        &mut self.0[i / PROOF_PAGE][i % PROOF_PAGE]
    }
    fn loan(&mut self, page: usize) -> &mut [u64] {
        self.0
            .get_mut(page)
            .map_or(&mut [], |p| p.as_flattened_mut())
    }
    pub(crate) fn iter(&self) -> impl Iterator<Item = &[u64; N]> {
        self.0.iter().flatten()
    }
}

pub(crate) struct ViewsProofClaims {
    sessions: Vec<crate::snapshot::host::Session>,
    stream: [u64; 13],
    live: ViewsRecords<10>,
    deps: ViewsRecords<4>,
    events: ViewsRecords<1>,
    groups: ViewsRecords<2>,
    opened: bool,
    appended: usize,
}
impl ViewsProofClaims {
    fn new(slots: usize) -> Self {
        let mut claims = Self {
            sessions: Vec::new(),
            stream: [0; 13],
            live: Default::default(),
            deps: Default::default(),
            events: Default::default(),
            groups: Default::default(),
            opened: false,
            appended: 0,
        };
        for _ in 0..slots {
            claims.live.push([0; 10]);
        }
        claims.reserve(claims.live.0.len().max(1));
        claims
    }
    fn reserve(&mut self, count: usize) {
        while self.sessions.len() < count {
            let mut session = crate::snapshot::host::Session::new(1).unwrap();
            session.create(0).unwrap();
            self.sessions.push(session);
        }
    }

    fn project(
        snapshot: &mut crate::snapshot::host::Session,
        value: &Erased,
        token: &mut u64,
    ) -> Erased {
        use crate::views_word::Token;
        let Some(source) = (&**value as &dyn Any).downcast_ref::<Buffer<Token>>() else {
            // Game-defined clones can panic, capture state or own other storage.
            return value.boxed();
        };
        let Some(word) = source.0.as_ref() else {
            return value.empty();
        };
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
        let snapshot = &mut self.sessions[slot.unwrap_or(0) / PROOF_PAGE];
        let value = Self::project(snapshot, &row.value, &mut current);
        let before = row
            .before
            .as_ref()
            .map(|v| Self::project(snapshot, v, &mut prior));
        if let Some(i) = slot.filter(|_| current != 0) {
            let item = self.live.at_mut(i);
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

    pub(crate) fn capture(
        &mut self,
        revision: u64,
        loans: (ViewsRecords<4>, ViewsRecords<2>),
        breaks: &[crate::Entity],
    ) {
        (self.deps, self.groups) = loans;
        for e in breaks {
            self.events
                .push([(u64::from(e.index) << 32) | u64::from(e.generation)]);
        }
        let count = self
            .live
            .0
            .len()
            .max(self.deps.0.len())
            .max(self.events.0.len())
            .max(self.groups.0.len());
        self.reserve(count);
        let snapshot = &mut self.sessions[0];
        assert_eq!(
            snapshot
                .begin(
                    0,
                    revision,
                    self.live.len() as u64,
                    self.deps.len() as u64,
                    self.events.len() as u64,
                    self.groups.len() as u64,
                    &mut self.stream
                )
                .unwrap(),
            1
        );
        self.opened = true;
        for (i, snapshot) in self.sessions.iter_mut().take(count).enumerate() {
            let (live, deps, events, groups) = (
                self.live.loan(i),
                self.deps.loan(i),
                self.events.loan(i),
                self.groups.loan(i),
            );
            assert_eq!(
                snapshot
                    .append(0, revision, live, deps, events, groups, &mut self.stream)
                    .unwrap(),
                1
            );
            self.appended += 1;
            for loan in [live, deps, events, groups] {
                loan.fill(0);
            }
        }
        let snapshot = &mut self.sessions[0];
        assert_eq!(snapshot.seal(0, revision, &mut self.stream).unwrap(), 1);
    }

    pub(crate) fn resume(
        &mut self,
        looks: &mut Looks,
        scopes: &mut crate::present::Scopes,
    ) -> Vec<crate::Entity> {
        use crate::views_word::Token;
        let mut header = [0; 2];
        for (i, snapshot) in self.sessions.iter_mut().take(self.appended).enumerate() {
            assert_eq!(
                snapshot
                    .read(
                        0,
                        &self.stream,
                        self.live.loan(i),
                        self.deps.loan(i),
                        self.events.loan(i),
                        self.groups.loan(i),
                        &mut header
                    )
                    .unwrap(),
                1
            );
        }
        scopes.views_restore(&self.deps, &self.groups, header);
        for (i, item) in self.live.iter().enumerate() {
            if item[4] == 0 {
                continue;
            }
            let row = looks.rows.at_mut(i);
            row.value = boxed(Token(item[7] as u32));
            if item[9] != 0 {
                row.before = Some(boxed(Token(item[8] as u32)));
            }
        }
        self.events
            .iter()
            .map(|&[word]| crate::Entity {
                index: (word >> 32) as u32,
                generation: word as u32,
            })
            .collect()
    }
}
impl Drop for ViewsProofClaims {
    fn drop(&mut self) {
        // Close before handing pages back, also on an interrupted capture.
        let mut ok = true;
        if self.opened {
            let snapshot = &mut self.sessions[0];
            ok &= matches!(snapshot.close(0, &mut self.stream), Ok(1));
            for snapshot in self.sessions[..self.appended].iter_mut().rev() {
                ok &= matches!(snapshot.release(0, &mut self.stream), Ok(1));
            }
        }
        for snapshot in self.sessions.iter_mut().rev() {
            ok &= matches!(snapshot.retire(0), Ok(1));
        }
        if !std::thread::panicking() {
            assert!(ok, "proof retirement failed");
        }
    }
}
