use crate::transport::{blob, push, Raw, Words};
use std::sync::Mutex;
impl fmt::Display for StoreWhy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        OriginRefusal::Store(*self).fmt(f)
    }
}
impl fmt::Display for OriginRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use OriginRefusal::*;
        let (mut app, mut name) = ("", "");
        let (code, a, b) = match self {
            SourceAssigned => (301, 0, 0),
            IdCollision => (302, 0, 0),
            InvalidCatalog => (303, 0, 0),
            Descriptor => (304, 0, 0),
            ProductLinks { name: n } => {
                name = n;
                (305, 0, 0)
            }
            OtherApp { app: x, name: y } => {
                app = x;
                name = y;
                (306, 0, 0)
            }
            NotOpen => (307, 0, 0),
            Damaged => (308, 0, 0),
            RecoveryRequired => (309, 0, 0),
            EditSize(n) => (310, *n as u64, 0),
            KeyPresent { index } => (311, *index as u64, 0),
            KeyMissing { index } => (312, *index as u64, 0),
            InvalidWrite { index, reason } => (313, *index as u64, *reason as u64 + 1),
            InvalidWindow(reason) => (314, *reason as u64 + 1, 0),
            Store(why) => (315, *why as u64, 0),
        };
        let mut h = Words::new(128);
        loop {
            let v = ca_boundary::ffi::ca_origin_text(
                code,
                a,
                b,
                app.as_bytes(),
                name.as_bytes(),
                &mut h,
            )
            .unwrap();
            if h[1] == 13 {
                h.resize(h.len() * 2, 0);
                continue;
            }
            if v == 0 {
                return Err(fmt::Error);
            }
            return f.write_str(&String::lift(&h, v as u64));
        }
    }
}
fn invalid(word: u64) -> Invalid {
    crate::status(word as u32).unwrap_err()
}
fn refusal(h: &[u64], code: u32, name: &str) -> OriginRefusal {
    use OriginRefusal::*;
    let index = h[2] as usize;
    match code {
        301 => SourceAssigned,
        302 => IdCollision,
        303 => InvalidCatalog,
        304 => Descriptor,
        305 => ProductLinks { name: name.into() },
        307 => NotOpen,
        308 => Damaged,
        309 => RecoveryRequired,
        310 => EditSize(index),
        311 => KeyPresent { index },
        312 => KeyMissing { index },
        313 => InvalidWrite {
            index,
            reason: invalid(h[3]),
        },
        314 => InvalidWindow(invalid(h[2])),
        _ => panic!("origin status {code}"),
    }
}

// Reads through &self need an exclusive loan of the K scratch suffix.
// The lock protects only the loan. No user callback runs with it held.
struct Rows(Mutex<Words>);
pub struct OriginInterim<'a> {
    rows: Rows,
    stored: Option<OriginHead>,
    _lifetime: std::marker::PhantomData<&'a Descriptor<'a>>,
}
#[derive(Clone, Copy)]
pub struct EditLink(());
impl EditLink {
    pub const PROJECTED: Self = Self(());
}
type AdvanceResult = Result<Option<OriginHead>, OriginRefusal>;

fn prepare(
    catalog: &Descriptor,
    app: &str,
    name: &str,
    projected: bool,
) -> Result<Words, OriginRefusal> {
    let spec = catalog.ca_spec();
    let mut h = Words::new(128 + 4 * spec.len());
    loop {
        let status = ca_boundary::ffi::ca_session(
            0,
            36,
            projected as u32,
            0,
            0,
            &spec,
            app.as_bytes(),
            name.as_bytes(),
            &mut h,
        )
        .unwrap();
        if status == 13 {
            h.resize(h.len() * 2, 0);
            continue;
        }
        if status != 0 {
            return Err(refusal(&h, status, name));
        }
        h.resize(h[0] as usize, 0);
        return Ok(h);
    }
}
pub fn check_catalog<'a>(
    catalog: &'a Descriptor<'a>,
    app_id: &str,
    name: &str,
    projected: bool,
) -> Result<&'a Collection<'a>, OriginRefusal> {
    let h = prepare(catalog, app_id, name, projected)?;
    Ok(&catalog.collections[h[34] as usize])
}
fn unpack_head(h: &[u64]) -> Option<OriginHead> {
    (h[12] != 0).then(|| OriginHead {
        seq: h[13],
        last_op: (h[14] != 0).then(|| OperationId {
            epoch: h[15],
            counter: h[16],
        }),
    })
}
fn head_fields(head: OriginHead) -> [u64; 4] {
    [
        head.seq,
        head.last_op.is_some() as u64,
        head.last_op.map_or(0, |x| x.epoch),
        head.last_op.map_or(0, |x| x.counter),
    ]
}
fn begin(h: &mut Words, stored: Option<OriginHead>) {
    h[7] = h.len() as u64;
    h[12] = stored.is_some() as u64;
    h[13..17].copy_from_slice(&head_fields(stored.unwrap_or_default()));
}
fn invoke(h: &mut Words, op: u32, a: u64, b: u64, limit: usize) -> Result<u32, OriginRefusal> {
    let top = h.len();
    h.resize(top + 128, 0);
    loop {
        let status = ca_boundary::ffi::ca_session(
            op,
            u32::try_from(top).map_err(|_| OriginRefusal::Damaged)?,
            u32::try_from(a).map_err(|_| OriginRefusal::Damaged)?,
            u32::try_from(b).map_err(|_| OriginRefusal::Damaged)?,
            u32::try_from(limit).unwrap_or(u32::MAX),
            &[],
            &[],
            &[],
            h,
        )
        .unwrap();
        if status == 13 {
            h.resize(h.len() * 2, 0);
            continue;
        }
        let result = match status {
            0 | 316 => Ok(status),
            _ => Err(refusal(h, status, "")),
        };
        if op != 4 || status != 0 {
            h.resize(h[0] as usize, 0);
        }
        return result;
    }
}
fn post(h: &mut Words, e: &Edit) -> u64 {
    let mut offsets = vec![e.writes.len() as u64];
    for write in &e.writes {
        let fields = match write {
            Write::Add(row) => [0, row.lower(h), 0],
            Write::Put(row) => [1, row.lower(h), 0],
            Write::Set { key, fields } => [2, key.lower(h), fields.lower(h)],
            Write::Remove(key) => [3, key.lower(h), 0],
        };
        offsets.push(push(h, &fields));
    }
    let items = push(h, &offsets);
    let [seq, last, epoch, counter] = head_fields(e.expected_head);
    push(
        h,
        &[
            e.collection.into(),
            e.op.epoch,
            e.op.counter,
            seq,
            last,
            epoch,
            counter,
            items,
        ],
    )
}
impl Rows {
    fn window(
        &self,
        stored: Option<OriginHead>,
        cut: &Cut,
        reverse: bool,
        limit: usize,
    ) -> Result<OriginWindow, OriginRefusal> {
        let mut h = self.0.lock().unwrap();
        begin(&mut h, stored);
        let c = cut.lower(&mut h);
        invoke(&mut h, 4, c, reverse as u64, limit)?;
        let rows = Run::lift(&h, h[35]);
        let head = unpack_head(&h).unwrap();
        let top = h[0] as usize;
        h.resize(top, 0);
        Ok(OriginWindow { head, rows })
    }
    #[cfg(test)]
    fn values(&self) -> Run {
        let stored = unpack_head(&self.0.lock().unwrap());
        self.window(stored, &Cut::Low, false, usize::MAX)
            .unwrap()
            .rows
    }
}
impl<'a> OriginInterim<'a> {
    pub fn admit(
        catalog: &'a Descriptor<'a>,
        app_id: &'a str,
        name: &'a str,
    ) -> Result<Self, OriginRefusal> {
        Self::admit_selected(catalog, app_id, name, None)
    }
    pub fn admit_selected(
        catalog: &'a Descriptor<'a>,
        app_id: &'a str,
        name: &'a str,
        edit: Option<EditLink>,
    ) -> Result<Self, OriginRefusal> {
        let h = prepare(catalog, app_id, name, edit.is_some())?;
        Ok(Self {
            stored: unpack_head(&h),
            rows: Rows(Mutex::new(h)),
            _lifetime: std::marker::PhantomData,
        })
    }
    pub fn uncertain_next(&mut self, outcome: Uncertain) {
        let h = self.rows.0.get_mut().unwrap();
        begin(h, self.stored);
        invoke(h, 5, outcome as u64 + 1, 0, 0).unwrap();
    }
    fn advance_ordered<const PROJECTED: bool>(
        &mut self,
        edit: Edit,
        mut visit: impl FnMut(usize),
    ) -> AdvanceResult {
        let h = self.rows.0.get_mut().unwrap();
        begin(h, self.stored);
        let e = post(h, &edit);
        let result = invoke(h, 3, e, 0, 0);
        visit(h[19] as usize);
        self.stored = unpack_head(h);
        match result? {
            316 => Ok(None),
            _ => Ok(self.stored),
        }
    }
    #[cfg(test)]
    fn read_with(
        &self,
        from: &Cut,
        reverse: bool,
        limit: usize,
        materialize: impl FnMut(&Presented) -> Presented,
    ) -> Result<OriginWindow, OriginRefusal> {
        let mut result = self.read(from, reverse, limit)?;
        result.rows = result.rows.iter().map(materialize).collect();
        Ok(result)
    }
}
impl OriginPort for OriginInterim<'_> {
    fn open(&mut self, app: &str, name: &str) -> Result<OriginHead, OriginRefusal> {
        let h = self.rows.0.get_mut().unwrap();
        begin(h, self.stored);
        let a = blob(h, app.as_bytes());
        let b = blob(h, name.as_bytes());
        invoke(h, 1, a, b, 0)?;
        Ok(unpack_head(h).unwrap())
    }
    fn head(&self) -> Result<OriginHead, OriginRefusal> {
        let mut h = self.rows.0.lock().unwrap();
        begin(&mut h, self.stored);
        invoke(&mut h, 2, 0, 0, 0)?;
        Ok(unpack_head(&h).unwrap())
    }
    fn edit(&mut self, edit: Edit) -> EditDelivery {
        let op = edit.op;
        match self.advance_ordered::<false>(edit, |_| {}) {
            Ok(None) => EditDelivery::Reconcile { op },
            Ok(Some(head)) => EditDelivery::Answer(EditReply::Committed { op, head }),
            Err(why) => EditDelivery::Answer(EditReply::Refused { op, why }),
        }
    }
    fn read(&self, from: &Cut, reverse: bool, limit: usize) -> Result<OriginWindow, OriginRefusal> {
        self.rows.window(self.stored, from, reverse, limit)
    }
}
#[cfg(test)]
mod tests;
