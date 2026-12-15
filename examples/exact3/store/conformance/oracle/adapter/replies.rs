// Canonical encoding for the closed set of Store replies. Lengths precede
// byte strings and lists. Debug formatting only supplies failure text.
trait Wire {
    fn send(&self, dst: &mut Vec<u8>);
    fn packet(&self) -> Vec<u8> {
        let mut v = Vec::new();
        self.send(&mut v);
        v
    }
}
impl<T: Wire> Wire for &T {
    fn send(&self, d: &mut Vec<u8>) {
        T::send(*self, d)
    }
}
impl Wire for () {
    fn send(&self, _: &mut Vec<u8>) {}
}
impl Wire for bool {
    fn send(&self, d: &mut Vec<u8>) {
        d.push(*self as u8)
    }
}
impl Wire for usize {
    fn send(&self, d: &mut Vec<u8>) {
        d.extend((*self as u64).to_le_bytes())
    }
}
impl Wire for Vec<u8> {
    fn send(&self, d: &mut Vec<u8>) {
        self.len().send(d);
        d.extend(self)
    }
}
impl Wire for Refusal {
    fn send(&self, d: &mut Vec<u8>) {
        let (tag, a, b, text) = refusal_fields(self);
        d.extend(tag.to_le_bytes());
        d.extend(a.to_le_bytes());
        d.extend(b.to_le_bytes());
        text.as_bytes().to_vec().send(d)
    }
}
impl Wire for Batch {
    fn send(&self, d: &mut Vec<u8>) {
        for (k, v) in self.entries() {
            k.to_vec().send(d);
            v.map(<[u8]>::to_vec).send(d)
        }
    }
}
impl<T: Wire> Wire for Option<T> {
    fn send(&self, d: &mut Vec<u8>) {
        self.is_some().send(d);
        if let Some(v) = self {
            v.send(d)
        }
    }
}
impl<T: Wire> Wire for Result<T, Refusal> {
    fn send(&self, d: &mut Vec<u8>) {
        self.is_ok().send(d);
        match self {
            Ok(v) => v.send(d),
            Err(e) => e.send(d),
        }
    }
}
impl Wire for Answers {
    fn send(&self, d: &mut Vec<u8>) {
        self.len().send(d);
        for a in self {
            a.send(d)
        }
    }
}
impl Wire for Rows {
    fn send(&self, d: &mut Vec<u8>) {
        self.len().send(d);
        for (k, v) in self {
            k.send(d);
            v.send(d)
        }
    }
}
impl Wire for VisitorReads {
    fn send(&self, d: &mut Vec<u8>) {
        self.len().send(d);
        for (k, v, a) in self {
            k.send(d);
            v.send(d);
            a.send(d)
        }
    }
}
fn same<T: Wire>(a: &T, b: &T) -> bool {
    let (a, b) = (a.packet(), b.packet());
    let mut pos = 0usize;
    loop {
        let end = pos + (a.len().max(b.len()) - pos).min(u32::MAX as usize);
        let x = &a[pos..end.min(a.len())];
        let y = &b[pos..end.min(b.len())];
        if sc_k::sc_reply(true, true, x, y).unwrap() != 0 {
            return false;
        }
        if end == a.len().max(b.len()) {
            return true;
        }
        pos = end;
    }
}

struct Check {
    seed: u64,
    step: usize,
}
impl Check {
    fn difference(&self, operation: &'static str, detail: String) -> Difference {
        Difference {
            seed: self.seed,
            step: self.step,
            operation,
            detail,
        }
    }
    fn accept<T>(&self, op: &'static str, r: Result<T, Refusal>) -> Result<T, Difference> {
        match sc_k::sc_reply(true, r.is_ok(), &[], &[]).unwrap() {
            0 => Ok(r.ok().unwrap()),
            _ => Err(self.difference(op, refusal_text(&r.err().unwrap()))),
        }
    }
    fn equal<T: Debug + Wire>(
        &self,
        op: &'static str,
        expected: T,
        found: T,
    ) -> Result<(), Difference> {
        if same(&expected, &found) {
            return Ok(());
        }
        let mut dst = vec![0; 1060];
        // Only split at the ABI width. K chooses the preview boundary.
        let expected = format!("{expected:?}");
        let found = format!("{found:?}");
        let n = sc_k::sc_difference(
            &expected.as_bytes()[..expected.floor_char_boundary(u32::MAX as usize)],
            &found.as_bytes()[..found.floor_char_boundary(u32::MAX as usize)],
            &mut dst,
        )
        .unwrap();
        dst.truncate(n as usize);
        Err(self.difference(op, String::from_utf8(dst).unwrap()))
    }
    fn answers<T: Debug + Wire>(
        &self,
        op: &'static str,
        want: Result<T, Refusal>,
        got: Result<T, Refusal>,
    ) -> Result<(), Difference> {
        match sc_k::sc_reply(want.is_ok(), got.is_ok(), &[], &[]).unwrap() {
            1 => Err(self.difference("reference read", refusal_text(&want.unwrap_err()))),
            2 => Err(self.difference(op, refusal_text(&got.unwrap_err()))),
            _ => self.equal(op, want.unwrap(), got.unwrap()),
        }
    }
    fn pair<T: Debug + Wire>(
        &self,
        tag: u32,
        label: &'static str,
        model: impl FnOnce() -> Result<T, Refusal>,
        live: impl FnOnce() -> Result<T, Refusal>,
    ) -> Result<(), Difference> {
        let mut model = Some(model);
        let mut live = Some(live);
        let mut want = None;
        for op in Requests::new(tag) {
            match op {
                6 | 8 | 10 => want = Some(model.take().unwrap()()),
                7 | 9 | 11 => self.answers(label, want.take().unwrap(), live.take().unwrap()())?,
                _ => unreachable!(),
            }
        }
        Ok(())
    }
    fn space(&self, store: &impl Store) -> Result<(), Difference> {
        let s = self.accept("space", store.space())?;
        self.equal(
            "reclaimable fits disk",
            true,
            sc_k::sc_space(s.disk, s.reclaimable).unwrap(),
        )
    }
    fn maintain(&self, store: &mut impl Store) -> Result<(), Difference> {
        let (mut op, mut bytes, mut owed) = (0, 0, false);
        let mut state = [0; 3];
        loop {
            op = sc_k::sc_maintenance(&mut state, op, bytes, owed).unwrap();
            match op {
                0 => return Ok(()),
                1 => {
                    bytes = self
                        .accept("space before maintenance", store.space())?
                        .reclaimable
                }
                2 => owed = self.accept("maintain", store.maintain())?,
                3 => {
                    bytes = self
                        .accept("space after maintenance", store.space())?
                        .reclaimable
                }
                4 => return self.equal("maintenance reclaimable", true, false),
                5 => return Err(self.difference("maintenance settles", owed_text(state[1]))),
                _ => unreachable!(),
            }
        }
    }
    fn stale_reads(
        &self,
        stale: &impl Store,
        current: &mut impl Store,
        model: &mut impl Store,
        keys: &[&[u8]],
        batch: &Batch,
    ) -> Result<(), Difference> {
        let (mut before, mut after, mut found) = (Vec::new(), Vec::new(), Vec::new());
        let (mut op, mut index, mut view) = (0, 0, 0);
        let mut wanted = Tape::default();
        loop {
            op = sc_k::sc_request(9, op, false, index as u64, found.len() as u64, self.seed)
                .unwrap();
            match op {
                0 => return Ok(()),
                22 => before = self.accept("read before successor commit", model.get_many(keys))?,
                23 => self.accept(
                    "reference successor commit",
                    model.commit(batch, Durability::Strict),
                )?,
                24 => self.accept(
                    "successor commit",
                    current.commit(batch, Durability::Strict),
                )?,
                25 => after = self.accept("reference successor read", model.get_many(keys))?,
                26 => self.equal(
                    "successor changes the probe keys",
                    true,
                    !same(&before, &after),
                )?,
                27 => found = self.accept("stale get_many", stale.get_many(keys))?,
                28 => {
                    view = sc_k::sc_view(
                        !same(&before, &after),
                        same(&found, &before),
                        same(&found, &after),
                    )
                    .unwrap();
                    self.equal("stale read sees one committed state", true, view != 0)?;
                }
                29 => {
                    let key = keys[index];
                    let value = &found[index];
                    self.equal("stale get", Ok(value.clone()), stale.get(key))?;
                    let v = value.as_deref().unwrap_or_default();
                    wanted
                        .bytes
                        .resize(wanted.progress[0] as usize + 12 + key.len() + v.len(), 0);
                    assert!(sc_k::sc_stale_row(
                        &mut wanted.progress,
                        &mut wanted.bytes,
                        key,
                        v,
                        value.is_some()
                    )
                    .unwrap());
                    index += 1;
                }
                30 => {
                    let range = Range {
                        lo: Bound::Included(keys[0]),
                        hi: Bound::Included(keys[1]),
                        ..ALL
                    };
                    self.equal(
                        "stale range",
                        std::mem::take(&mut wanted)
                            .finish(Ok(()), |k, v, _| (k.to_vec(), v.to_vec())),
                        rows(stale, range, usize::MAX),
                    )?;
                }
                31 => println!(
                    "stale get, get_many and range see the {} committed state",
                    if view == 2 { "live" } else { "retained" }
                ),
                _ => unreachable!(),
            }
        }
    }
}

fn refusal_fields(error: &Refusal) -> (u32, u64, u64, &str) {
    use exact_store_api::{Refusal::*, StoreKind};
    match error {
        KeyOutOfBounds { bytes } => (1, *bytes as u64, 0, ""),
        ReservedKey => (2, 0, 0, ""),
        BatchOutOfBounds => (3, 0, 0, ""),
        Superseded {
            requested,
            recorded,
        } => (4, *requested, *recorded, ""),
        Busy => (5, 0, 0, ""),
        Full => (6, 0, 0, ""),
        HostFailure(reason) => (7, 0, 0, reason),
        AccessDenied(reason) => (8, 0, 0, reason),
        NotAByteStore => (9, 0, 0, ""),
        UnsupportedFormat { version } => (10, *version as u64, 0, ""),
        DifferentStoreKind { found } => (
            11,
            match found {
                StoreKind::NumberedFiles => 0,
                StoreKind::NativeFileDirectory => 1,
                StoreKind::Sqlite => 2,
            },
            0,
            "",
        ),
        DifferentPartition => (12, 0, 0, ""),
        CannotRecover(reason) => (13, 0, 0, reason),
    }
}
fn refusal_text(error: &Refusal) -> String {
    let (tag, a, b, text) = refusal_fields(error);
    // Only the three free-form reasons carry text, always as the suffix.
    let (reason, tail) = text.split_at(text.floor_char_boundary(65536));
    let mut dst = vec![0; 128 + reason.len()];
    let n = sc_k::sc_refusal(tag, a, b, reason.as_bytes(), &mut dst).unwrap();
    let mut message = String::from_utf8(dst[..n as usize].to_vec()).unwrap();
    message.push_str(tail);
    message
}
fn owed_text(count: u64) -> String {
    let mut dst = [0; 64];
    let n = sc_k::sc_unsatisfied(count, &mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
